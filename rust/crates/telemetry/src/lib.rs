//! Read-only, bounded, cross-platform telemetry collection.
//!
//! The collector intentionally excludes command lines, environment variables,
//! usernames, executable paths, file contents, IP addresses, and MAC addresses.

use std::time::{SystemTime, UNIX_EPOCH};

use dbsare_foundation::is_uuid_v4;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sysinfo::{MemoryRefreshKind, Networks, ProcessRefreshKind, RefreshKind, System};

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
            return Err(TelemetryError::InvalidEvent("unsupported telemetry schema".to_owned()));
        }
        if !is_uuid_v4(&self.event_id) {
            return Err(TelemetryError::InvalidEvent("event_id must be a canonical UUIDv4".to_owned()));
        }
        if self.correlation_id.as_deref().is_some_and(|value| !is_uuid_v4(value)) {
            return Err(TelemetryError::InvalidEvent("correlation_id must be a canonical UUIDv4 or null".to_owned()));
        }
        if !matches!(self.platform.as_str(), "windows" | "linux") {
            return Err(TelemetryError::InvalidEvent("unsupported telemetry platform".to_owned()));
        }
        if !matches!(
            self.event_type.as_str(),
            "host.snapshot" | "process.snapshot" | "network_interface.snapshot" | "service.snapshot"
        ) {
            return Err(TelemetryError::InvalidEvent("unknown telemetry event type".to_owned()));
        }
        if !matches!(self.sensitivity.as_str(), "internal" | "restricted") {
            return Err(TelemetryError::InvalidEvent("invalid sensitivity label".to_owned()));
        }
        if !self.payload.is_object() {
            return Err(TelemetryError::InvalidEvent("telemetry payload must be an object".to_owned()));
        }
        if self.collector.name.is_empty()
            || self.collector.name.len() > 128
            || self.collector.version.is_empty()
            || self.collector.version.len() > 32
            || self.collector.method.is_empty()
            || self.collector.method.len() > 128
        {
            return Err(TelemetryError::InvalidEvent("collector metadata is outside its bounds".to_owned()));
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
}

impl std::fmt::Display for TelemetryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedPlatform => write!(formatter, "telemetry platform is unsupported"),
            Self::InvalidEvent(message) => write!(formatter, "invalid telemetry event: {message}"),
            Self::RandomSource(message) => write!(formatter, "telemetry event ID generation failed: {message}"),
        }
    }
}

impl std::error::Error for TelemetryError {}

/// A long-lived collector. Keep the sysinfo state between snapshots so delta
/// counters and CPU measurements are based on successive refreshes.
pub struct TelemetryCollector {
    system: System,
    networks: Networks,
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
            networks: Networks::new_with_refreshed_list(),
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
        self.networks.refresh(true);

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

        let mut interfaces: Vec<_> = self.networks.iter().collect();
        interfaces.sort_by(|left, right| left.0.cmp(right.0));
        let network_truncated = interfaces.len() > MAX_NETWORK_INTERFACES;
        for (name, data) in interfaces.into_iter().take(MAX_NETWORK_INTERFACES) {
            let interface_name: String = name.chars().take(128).collect();
            let payload = json!({
                "interface_name": interface_name,
                "bytes_received_total": data.total_received(),
                "bytes_transmitted_total": data.total_transmitted(),
                "bytes_received_delta": data.received(),
                "bytes_transmitted_delta": data.transmitted(),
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
        fn BCryptGenRandom(
            algorithm: *mut c_void,
            buffer: *mut u8,
            length: u32,
            flags: u32,
        ) -> i32;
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
        let fixture = include_str!(
            "../../../../tests/fixtures/contracts/telemetry_host_v1.json"
        );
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
            batch.events.iter().filter(|event| event.event_type == "process.snapshot").count()
                <= MAX_PROCESS_EVENTS
        );
        assert!(
            batch.events.iter().filter(|event| event.event_type == "network_interface.snapshot").count()
                <= MAX_NETWORK_INTERFACES
        );
        for event in batch.events.iter().filter(|event| event.event_type == "process.snapshot") {
            let payload = event.payload.as_object().unwrap();
            assert!(payload.contains_key("pid"));
            assert!(!payload.contains_key("command_line"));
            assert!(!payload.contains_key("environment"));
            assert!(!payload.contains_key("executable_path"));
            assert!(!payload.contains_key("username"));
        }
    }

    #[test]
    fn collector_propagates_correlation_id() {
        let mut collector = TelemetryCollector::new();
        let correlation = "123e4567-e89b-42d3-a456-426614174000";
        let batch = collector.collect(Some(correlation)).unwrap();
        assert!(batch.events.iter().all(|event| {
            event.correlation_id.as_deref() == Some(correlation)
        }));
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
