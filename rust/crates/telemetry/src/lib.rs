//! Read-only, bounded, cross-platform telemetry collection.
//!
//! The collector intentionally excludes command lines, environment variables,
//! usernames, executable paths, file contents, IP addresses, and MAC addresses.

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
compile_error!("DBSARE telemetry currently supports Windows and Linux only");

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use dbsare_foundation::is_uuid_v4;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sysinfo::{MemoryRefreshKind, ProcessRefreshKind, RefreshKind, System};

pub const TELEMETRY_SCHEMA: &str = "dbsare.telemetry-event";
pub const TELEMETRY_SCHEMA_VERSION: u32 = 1;
pub const COLLECTOR_NAME: &str = "dbsare.sysinfo";
pub const COLLECTOR_VERSION: &str = "0.1.0";
pub const MAX_PROCESS_EVENTS: usize = 512;
pub const MAX_NETWORK_INTERFACES: usize = 64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TelemetryEvent {
    pub schema: String,
    pub schema_version: u32,
    pub event_id: String,
    pub correlation_id: Option<String>,
    pub observed_at_unix_ms: u64,
    pub platform: String,
    pub event_type: String,
    pub collector: CollectorMetadata,
    pub sensitivity: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CollectorMetadata {
    pub name: String,
    pub version: String,
    pub method: String,
}

impl TelemetryEvent {
    pub fn validate(&self) -> Result<(), TelemetryError> {
        if self.schema != TELEMETRY_SCHEMA || self.schema_version != TELEMETRY_SCHEMA_VERSION {
            return Err(TelemetryError::InvalidEvent(
                "unsupported telemetry schema".to_owned(),
            ));
        }
        if !is_uuid_v4(&self.event_id) {
            return Err(TelemetryError::InvalidEvent(
                "event_id must be a canonical UUIDv4".to_owned(),
            ));
        }
        if self
            .correlation_id
            .as_deref()
            .is_some_and(|value| !is_uuid_v4(value))
        {
            return Err(TelemetryError::InvalidEvent(
                "correlation_id must be a canonical UUIDv4 or null".to_owned(),
            ));
        }
        if !matches!(self.platform.as_str(), "windows" | "linux") {
            return Err(TelemetryError::InvalidEvent(
                "unsupported telemetry platform".to_owned(),
            ));
        }
        if !matches!(
            self.event_type.as_str(),
            "host.snapshot"
                | "process.snapshot"
                | "network_interface.snapshot"
                | "service.snapshot"
        ) {
            return Err(TelemetryError::InvalidEvent(
                "unknown telemetry event type".to_owned(),
            ));
        }
        if !matches!(self.sensitivity.as_str(), "internal" | "restricted") {
            return Err(TelemetryError::InvalidEvent(
                "invalid sensitivity label".to_owned(),
            ));
        }
        if !self.payload.is_object() {
            return Err(TelemetryError::InvalidEvent(
                "telemetry payload must be an object".to_owned(),
            ));
        }
        if self.collector.name.is_empty()
            || self.collector.name.len() > 128
            || self.collector.version.is_empty()
            || self.collector.version.len() > 32
            || self.collector.method.is_empty()
            || self.collector.method.len() > 128
        {
            return Err(TelemetryError::InvalidEvent(
                "collector metadata is outside its bounds".to_owned(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TelemetryBatch {
    pub observed_at_unix_ms: u64,
    pub events: Vec<TelemetryEvent>,
    pub truncated: bool,
}

#[derive(Debug)]
pub enum TelemetryError {
    UnsupportedPlatform,
    InvalidEvent(String),
    RandomSource(String),
    Collection(String),
}

impl std::fmt::Display for TelemetryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedPlatform => write!(formatter, "telemetry platform is unsupported"),
            Self::InvalidEvent(message) => write!(formatter, "invalid telemetry event: {message}"),
            Self::RandomSource(message) => {
                write!(formatter, "telemetry event ID generation failed: {message}")
            }
            Self::Collection(message) => {
                write!(formatter, "telemetry collection failed: {message}")
            }
        }
    }
}

impl std::error::Error for TelemetryError {}

/// A long-lived collector. Keep the sysinfo state between snapshots so delta
/// counters and CPU measurements are based on successive refreshes.
pub struct TelemetryCollector {
    system: System,
    network: NetworkCollector,
}

impl Default for TelemetryCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryCollector {
    pub fn new() -> Self {
        Self {
            system: System::new_with_specifics(refresh_kind()),
            network: NetworkCollector::default(),
        }
    }

    pub fn collect(
        &mut self,
        correlation_id: Option<&str>,
    ) -> Result<TelemetryBatch, TelemetryError> {
        if !sysinfo::IS_SUPPORTED_SYSTEM {
            return Err(TelemetryError::UnsupportedPlatform);
        }
        if correlation_id.is_some_and(|value| !is_uuid_v4(value)) {
            return Err(TelemetryError::InvalidEvent(
                "correlation_id must be a canonical UUIDv4".to_owned(),
            ));
        }

        self.system.refresh_specifics(refresh_kind());
        let network_snapshots = self.network.collect()?;

        let observed_at = now_unix_ms();
        let correlation = correlation_id.map(str::to_owned);
        let mut events = Vec::new();

        events.push(build_event(
            "host.snapshot",
            host_payload(&self.system),
            observed_at,
            correlation.clone(),
        )?);

        let mut processes: Vec<_> = self.system.processes().iter().collect();
        processes.sort_by_key(|(pid, _)| pid.as_u32());
        let process_truncated = processes.len() > MAX_PROCESS_EVENTS;
        for (pid, process) in processes.into_iter().take(MAX_PROCESS_EVENTS) {
            let name: String = process.name().to_string_lossy().chars().take(256).collect();
            let cpu = process.cpu_usage();
            let payload = json!({
                "pid": pid.as_u32(),
                "parent_pid": process.parent().map(|parent| parent.as_u32()),
                "name": name,
                "status": format!("{:?}", process.status()),
                "cpu_usage_percent": if cpu.is_finite() { Some(cpu.max(0.0)) } else { None },
                "memory_bytes": process.memory(),
                "start_time_unix_seconds": process.start_time(),
            });
            events.push(build_event(
                "process.snapshot",
                payload,
                observed_at,
                correlation.clone(),
            )?);
        }

        let network_truncated = network_snapshots.len() > MAX_NETWORK_INTERFACES;
        for data in network_snapshots.into_iter().take(MAX_NETWORK_INTERFACES) {
            let payload = json!({
                "interface_name": data.name,
                "bytes_received_total": data.received_total,
                "bytes_transmitted_total": data.transmitted_total,
                "bytes_received_delta": data.received_delta,
                "bytes_transmitted_delta": data.transmitted_delta,
            });
            events.push(build_event(
                "network_interface.snapshot",
                payload,
                observed_at,
                correlation.clone(),
            )?);
        }

        for event in &events {
            event.validate()?;
        }

        Ok(TelemetryBatch {
            observed_at_unix_ms: observed_at,
            events,
            truncated: process_truncated || network_truncated,
        })
    }
}

#[derive(Debug, Clone)]
struct NetworkSample {
    name: String,
    received: u64,
    transmitted: u64,
    counter_bits: u8,
}

#[derive(Debug, Clone)]
struct NetworkSnapshot {
    name: String,
    received_total: u64,
    transmitted_total: u64,
    received_delta: u64,
    transmitted_delta: u64,
}

#[derive(Debug, Clone, Copy)]
struct NetworkCounterState {
    last_received: u64,
    last_transmitted: u64,
    received_total: u64,
    transmitted_total: u64,
    counter_bits: u8,
}

#[derive(Default)]
struct NetworkCollector {
    previous: HashMap<String, NetworkCounterState>,
}

impl NetworkCollector {
    fn collect(&mut self) -> Result<Vec<NetworkSnapshot>, TelemetryError> {
        let mut samples = platform_network_samples()?;
        samples.sort_by(|left, right| left.name.cmp(&right.name));
        let mut snapshots = Vec::with_capacity(samples.len().min(MAX_NETWORK_INTERFACES + 1));
        for sample in samples.into_iter().take(MAX_NETWORK_INTERFACES + 1) {
            let state = self.previous.get(&sample.name).copied();
            let (received_delta, transmitted_delta, received_total, transmitted_total) = match state
            {
                Some(previous) => {
                    let received_delta =
                        counter_delta(previous.last_received, sample.received, sample.counter_bits);
                    let transmitted_delta = counter_delta(
                        previous.last_transmitted,
                        sample.transmitted,
                        sample.counter_bits,
                    );
                    (
                        received_delta,
                        transmitted_delta,
                        previous.received_total.saturating_add(received_delta),
                        previous.transmitted_total.saturating_add(transmitted_delta),
                    )
                }
                None => (0, 0, sample.received, sample.transmitted),
            };
            self.previous.insert(
                sample.name.clone(),
                NetworkCounterState {
                    last_received: sample.received,
                    last_transmitted: sample.transmitted,
                    received_total,
                    transmitted_total,
                    counter_bits: sample.counter_bits,
                },
            );
            snapshots.push(NetworkSnapshot {
                name: sample.name,
                received_total,
                transmitted_total,
                received_delta,
                transmitted_delta,
            });
        }
        Ok(snapshots)
    }
}

fn counter_delta(previous: u64, current: u64, counter_bits: u8) -> u64 {
    if counter_bits == 32 {
        (current as u32).wrapping_sub(previous as u32) as u64
    } else if current >= previous {
        current - previous
    } else {
        // A 64-bit interface counter reset after an interface/driver restart.
        current
    }
}

#[cfg(target_os = "linux")]
fn platform_network_samples() -> Result<Vec<NetworkSample>, TelemetryError> {
    let content = std::fs::read_to_string("/proc/net/dev")
        .map_err(|error| TelemetryError::Collection(error.to_string()))?;
    let mut samples = Vec::new();
    for line in content.lines().skip(2) {
        let Some((interface, counters)) = line.split_once(':') else {
            continue;
        };
        let name = interface.trim();
        if name.is_empty() {
            continue;
        }
        let values: Vec<u64> = counters
            .split_whitespace()
            .filter_map(|value| value.parse::<u64>().ok())
            .collect();
        if values.len() < 9 {
            continue;
        }
        samples.push(NetworkSample {
            name: name.chars().take(128).collect(),
            received: values[0],
            transmitted: values[8],
            counter_bits: 64,
        });
        if samples.len() > MAX_NETWORK_INTERFACES {
            break;
        }
    }
    Ok(samples)
}

#[cfg(windows)]
fn platform_network_samples() -> Result<Vec<NetworkSample>, TelemetryError> {
    use std::ffi::c_void;
    use std::ptr;

    // MIB_IFROW is the Windows IP Helper API's legacy counter row. Only the
    // interface index and byte counters are read; physical-address bytes are
    // deliberately never accessed or copied into DBSARE data structures.
    #[repr(C)]
    #[allow(dead_code)]
    struct MibIfRow {
        name: [u16; 256],
        index: u32,
        interface_type: u32,
        mtu: u32,
        speed: u32,
        physical_address_length: u32,
        physical_address: [u8; 8],
        admin_status: u32,
        oper_status: u32,
        last_change: u32,
        in_octets: u32,
        in_unicast_packets: u32,
        in_non_unicast_packets: u32,
        in_discards: u32,
        in_errors: u32,
        in_unknown_protocols: u32,
        out_octets: u32,
        out_unicast_packets: u32,
        out_non_unicast_packets: u32,
        out_discards: u32,
        out_errors: u32,
        out_queue_length: u32,
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetIfTable(table: *mut c_void, size: *mut u32, order: i32) -> u32;
    }

    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
    const MAX_IF_TABLE_BYTES: u32 = 1024 * 1024;
    let mut size = 0_u32;
    let first_status = unsafe { GetIfTable(ptr::null_mut(), &mut size, 0) };
    if first_status != ERROR_INSUFFICIENT_BUFFER && first_status != 0 {
        return Err(TelemetryError::Collection(format!(
            "GetIfTable size query failed with code {first_status}"
        )));
    }
    if size == 0 {
        return Ok(Vec::new());
    }
    if size > MAX_IF_TABLE_BYTES {
        return Err(TelemetryError::Collection(
            "Windows interface table exceeds its memory bound".to_owned(),
        ));
    }

    let word_count = (size as usize).div_ceil(8);
    let mut buffer = vec![0_u64; word_count];
    let status = unsafe { GetIfTable(buffer.as_mut_ptr().cast::<c_void>(), &mut size, 0) };
    if status != 0 {
        return Err(TelemetryError::Collection(format!(
            "GetIfTable failed with code {status}"
        )));
    }

    let base = buffer.as_ptr().cast::<u8>();
    let row_count = unsafe { ptr::read_unaligned(base.cast::<u32>()) as usize };
    let row_size = std::mem::size_of::<MibIfRow>();
    let required_size = 4_usize.saturating_add(row_count.saturating_mul(row_size));
    if required_size > size as usize {
        return Err(TelemetryError::Collection(
            "Windows interface table returned an invalid row count".to_owned(),
        ));
    }

    let mut samples = Vec::with_capacity(row_count.min(MAX_NETWORK_INTERFACES + 1));
    for index in 0..row_count.min(MAX_NETWORK_INTERFACES + 1) {
        let row = unsafe { base.add(4 + index * row_size).cast::<MibIfRow>() };
        let interface_index = unsafe { ptr::addr_of!((*row).index).read_unaligned() };
        let received = unsafe { ptr::addr_of!((*row).in_octets).read_unaligned() };
        let transmitted = unsafe { ptr::addr_of!((*row).out_octets).read_unaligned() };
        samples.push(NetworkSample {
            name: format!("ifindex-{interface_index}"),
            received: u64::from(received),
            transmitted: u64::from(transmitted),
            counter_bits: 32,
        });
    }
    Ok(samples)
}

#[cfg(not(any(target_os = "linux", windows)))]
fn platform_network_samples() -> Result<Vec<NetworkSample>, TelemetryError> {
    Err(TelemetryError::UnsupportedPlatform)
}

fn refresh_kind() -> RefreshKind {
    RefreshKind::nothing()
        .with_memory(MemoryRefreshKind::everything())
        .with_processes(
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .without_tasks(),
        )
}

fn host_payload(system: &System) -> Value {
    json!({
        "os_name": System::name(),
        "os_version": System::os_version(),
        "kernel_version": System::kernel_version(),
        "architecture": std::env::consts::ARCH,
        "cpu_count": std::thread::available_parallelism().map(|count| count.get()).unwrap_or(0),
        "memory_total_bytes": system.total_memory(),
        "memory_used_bytes": system.used_memory(),
        "uptime_seconds": System::uptime(),
    })
}

fn build_event(
    event_type: &str,
    payload: Value,
    observed_at_unix_ms: u64,
    correlation_id: Option<String>,
) -> Result<TelemetryEvent, TelemetryError> {
    let event = TelemetryEvent {
        schema: TELEMETRY_SCHEMA.to_owned(),
        schema_version: TELEMETRY_SCHEMA_VERSION,
        event_id: new_uuid_v4()?,
        correlation_id,
        observed_at_unix_ms,
        platform: if cfg!(windows) { "windows" } else { "linux" }.to_owned(),
        event_type: event_type.to_owned(),
        collector: CollectorMetadata {
            name: COLLECTOR_NAME.to_owned(),
            version: COLLECTOR_VERSION.to_owned(),
            method: "sysinfo".to_owned(),
        },
        sensitivity: "internal".to_owned(),
        payload,
    };
    event.validate()?;
    Ok(event)
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

fn new_uuid_v4() -> Result<String, TelemetryError> {
    let mut bytes = [0_u8; 16];
    fill_random_bytes(&mut bytes)?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Ok(format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3],
        bytes[4], bytes[5], bytes[6], bytes[7],
        bytes[8], bytes[9], bytes[10], bytes[11],
        bytes[12], bytes[13], bytes[14], bytes[15],
    ))
}

#[cfg(unix)]
fn fill_random_bytes(bytes: &mut [u8]) -> Result<(), TelemetryError> {
    use std::fs::File;
    use std::io::Read;

    File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(bytes))
        .map_err(|error| TelemetryError::RandomSource(error.to_string()))
}

#[cfg(windows)]
fn fill_random_bytes(bytes: &mut [u8]) -> Result<(), TelemetryError> {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(algorithm: *mut c_void, buffer: *mut u8, length: u32, flags: u32)
            -> i32;
    }

    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;
    let status = unsafe {
        BCryptGenRandom(
            null_mut(),
            bytes.as_mut_ptr(),
            bytes.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status >= 0 {
        Ok(())
    } else {
        Err(TelemetryError::RandomSource(format!(
            "BCryptGenRandom returned NTSTATUS {status:#x}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sysinfo::UpdateKind;

    #[test]
    fn network_counter_deltas_handle_wrap_and_reset() {
        assert_eq!(counter_delta(100, 150, 64), 50);
        assert_eq!(counter_delta(150, 10, 64), 10);
        assert_eq!(counter_delta(u32::MAX as u64 - 2, 3, 32), 6);
    }

    #[test]
    fn process_refresh_never_reads_command_line_environment_executable_path_or_user() {
        let refresh = ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .without_tasks();
        assert_eq!(refresh.cmd(), UpdateKind::Never);
        assert_eq!(refresh.environ(), UpdateKind::Never);
        assert_eq!(refresh.exe(), UpdateKind::Never);
        assert_eq!(refresh.cwd(), UpdateKind::Never);
        assert_eq!(refresh.user(), UpdateKind::Never);
        assert!(!refresh.tasks());
    }

    #[test]
    fn shared_host_fixture_deserializes_and_validates() {
        let fixture = include_str!("../../../../tests/fixtures/contracts/telemetry_host_v1.json");
        let event: TelemetryEvent = serde_json::from_str(fixture).unwrap();
        event.validate().unwrap();
        assert_eq!(event.event_type, "host.snapshot");
    }

    #[test]
    fn collector_emits_bounded_host_process_and_network_events() {
        let mut collector = TelemetryCollector::new();
        let batch = collector.collect(None).unwrap();
        assert!(!batch.events.is_empty());
        assert_eq!(batch.events[0].event_type, "host.snapshot");
        assert!(batch.events.iter().all(|event| event.validate().is_ok()));
        assert!(
            batch
                .events
                .iter()
                .filter(|event| event.event_type == "process.snapshot")
                .count()
                <= MAX_PROCESS_EVENTS
        );
        assert!(
            batch
                .events
                .iter()
                .filter(|event| event.event_type == "network_interface.snapshot")
                .count()
                <= MAX_NETWORK_INTERFACES
        );
        for event in batch
            .events
            .iter()
            .filter(|event| event.event_type == "process.snapshot")
        {
            let payload = event.payload.as_object().unwrap();
            assert!(payload.contains_key("pid"));
            assert!(!payload.contains_key("command_line"));
            assert!(!payload.contains_key("environment"));
            assert!(!payload.contains_key("executable_path"));
            assert!(!payload.contains_key("username"));
        }

        for event in batch
            .events
            .iter()
            .filter(|event| event.event_type == "network_interface.snapshot")
        {
            let payload = event.payload.as_object().unwrap();
            assert!(payload.contains_key("bytes_received_total"));
            assert!(payload.contains_key("bytes_transmitted_total"));
            assert!(!payload.contains_key("mac_address"));
            assert!(!payload.contains_key("ip_addresses"));
        }
    }

    #[test]
    fn collector_propagates_correlation_id() {
        let mut collector = TelemetryCollector::new();
        let correlation = "123e4567-e89b-42d3-a456-426614174000";
        let batch = collector.collect(Some(correlation)).unwrap();
        assert!(batch
            .events
            .iter()
            .all(|event| { event.correlation_id.as_deref() == Some(correlation) }));
    }

    #[test]
    fn generated_event_ids_are_uuid_v4() {
        let first = new_uuid_v4().unwrap();
        let second = new_uuid_v4().unwrap();
        assert!(is_uuid_v4(&first));
        assert!(is_uuid_v4(&second));
        assert_ne!(first, second);
    }
}
