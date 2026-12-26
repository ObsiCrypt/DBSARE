//! Read-only, bounded, cross-platform telemetry collection.
//!
//! The collector intentionally excludes command lines, environment variables,
//! usernames, executable paths, file contents, IP addresses, and MAC addresses.

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
compile_error!("DBSARE telemetry currently supports Windows and Linux only");

#[cfg(target_os = "linux")]
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use dbsare_foundation::is_uuid_v4;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sysinfo::{MemoryRefreshKind, RefreshKind, System};

pub const TELEMETRY_SCHEMA: &str = "dbsare.telemetry-event";
pub const TELEMETRY_SCHEMA_VERSION: u32 = 1;
pub const COLLECTOR_NAME: &str = "dbsare.telemetry";
pub const COLLECTOR_VERSION: &str = "0.1.0";
pub const MAX_PROCESS_EVENTS: usize = 128;
pub const MAX_NETWORK_INTERFACES: usize = 32;
pub const MAX_SERVICE_EVENTS: usize = 256;
pub const MAX_TELEMETRY_BATCH_BYTES: usize = 40 * 1024;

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
    Serialization(String),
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
            Self::Serialization(message) => {
                write!(formatter, "telemetry serialization failed: {message}")
            }
        }
    }
}

impl std::error::Error for TelemetryError {}

/// A long-lived collector. Host memory and network counters retain refresh state;
/// process enumeration uses bounded platform-native metadata snapshots.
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
            "sysinfo.system",
        )?);

        let (processes, process_truncated) = platform_process_snapshots()?;
        for process in processes {
            let payload = json!({
                "pid": process.pid,
                "parent_pid": process.parent_pid,
                "name": process.name,
                "status": process.status,
                "cpu_usage_percent": process.cpu_usage_percent,
                "memory_bytes": process.memory_bytes,
                "start_time_unix_seconds": process.start_time_unix_seconds,
            });
            events.push(build_event(
                "process.snapshot",
                payload,
                observed_at,
                correlation.clone(),
                process_collection_method(),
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
                network_collection_method(),
            )?);
        }

        let (service_snapshots, service_truncated) = platform_service_snapshots()?;
        for service in service_snapshots.into_iter().take(MAX_SERVICE_EVENTS) {
            events.push(build_event(
                "service.snapshot",
                json!({
                    "manager": service.manager,
                    "name": service.name,
                    "state": service.state,
                }),
                observed_at,
                correlation.clone(),
                service_collection_method(),
            )?);
        }

        for event in &events {
            event.validate()?;
        }

        let mut batch = TelemetryBatch {
            observed_at_unix_ms: observed_at,
            events,
            truncated: process_truncated || network_truncated || service_truncated,
        };
        loop {
            let serialized_size = serde_json::to_vec(&batch)
                .map_err(|error| TelemetryError::Serialization(error.to_string()))?
                .len();
            if serialized_size <= MAX_TELEMETRY_BATCH_BYTES {
                break;
            }
            let removable = batch
                .events
                .iter()
                .rposition(|event| event.event_type == "network_interface.snapshot")
                .or_else(|| {
                    batch
                        .events
                        .iter()
                        .rposition(|event| event.event_type == "service.snapshot")
                })
                .or_else(|| {
                    batch
                        .events
                        .iter()
                        .rposition(|event| event.event_type == "process.snapshot")
                });
            if let Some(index) = removable {
                batch.events.remove(index);
                batch.truncated = true;
            } else {
                return Err(TelemetryError::Serialization(
                    "host telemetry event exceeds the batch byte budget".to_owned(),
                ));
            }
        }
        Ok(batch)
    }
}

#[derive(Debug, Clone)]
struct ServiceSnapshot {
    manager: String,
    name: String,
    state: String,
}

fn service_collection_method() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "systemd.dbus.ListUnits"
    }
    #[cfg(target_os = "windows")]
    {
        "windows.scm.EnumServicesStatusEx"
    }
}

#[cfg(any(target_os = "linux", test))]
const SYSTEMD_DBUS_METHOD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

#[cfg(any(target_os = "linux", test))]
fn bounded_service_records<I>(records: I, limit: usize) -> (Vec<ServiceSnapshot>, bool)
where
    I: IntoIterator<Item = ServiceSnapshot>,
{
    let mut records = records.into_iter();
    let mut bounded = Vec::with_capacity(limit);
    while bounded.len() < limit {
        match records.next() {
            Some(record) => bounded.push(record),
            None => return (bounded, false),
        }
    }
    (bounded, records.next().is_some())
}

#[cfg(any(target_os = "windows", test))]
fn windows_scm_capability_state(error: Option<u32>, truncated: bool) -> &'static str {
    match error {
        Some(5) => "permission-denied",
        Some(_) => "unavailable",
        None if truncated => "available-truncated",
        None => "available",
    }
}

#[cfg(any(target_os = "linux", test))]
fn systemd_capability_state(
    systemd_present: bool,
    bus_available: bool,
    truncated: bool,
) -> &'static str {
    if !systemd_present {
        "unsupported"
    } else if !bus_available {
        "unavailable"
    } else if truncated {
        "available-truncated"
    } else {
        "available"
    }
}

#[cfg(target_os = "linux")]
fn platform_service_snapshots() -> Result<(Vec<ServiceSnapshot>, bool), TelemetryError> {
    let systemd_present = std::path::Path::new("/run/systemd/system").exists();
    if !systemd_present {
        return Ok((
            vec![service_capability(
                "systemd",
                systemd_capability_state(false, false, false),
            )],
            false,
        ));
    }

    match collect_systemd_services() {
        Ok((services, truncated)) => {
            let mut snapshots = Vec::with_capacity(services.len().saturating_add(1));
            snapshots.push(service_capability(
                "systemd",
                systemd_capability_state(true, true, truncated),
            ));
            snapshots.extend(services);
            Ok((snapshots, truncated))
        }
        Err(_) => Ok((
            vec![service_capability(
                "systemd",
                systemd_capability_state(true, false, false),
            )],
            false,
        )),
    }
}

#[cfg(target_os = "linux")]
fn collect_systemd_services() -> Result<(Vec<ServiceSnapshot>, bool), TelemetryError> {
    use zbus::blocking::connection::Builder;

    type UnitRow = (
        String,
        String,
        String,
        String,
        String,
        String,
        zbus::zvariant::OwnedObjectPath,
        u32,
        String,
        zbus::zvariant::OwnedObjectPath,
    );

    let connection = Builder::system()
        .map_err(|error| TelemetryError::Collection(error.to_string()))?
        .method_timeout(SYSTEMD_DBUS_METHOD_TIMEOUT)
        .max_queued(16)
        .build()
        .map_err(|error| TelemetryError::Collection(error.to_string()))?;

    let response = connection
        .call_method(
            Some("org.freedesktop.systemd1"),
            "/org/freedesktop/systemd1",
            Some("org.freedesktop.systemd1.Manager"),
            "ListUnits",
            &(),
        )
        .map_err(|error| TelemetryError::Collection(error.to_string()))?;

    let units: Vec<UnitRow> = response
        .body()
        .deserialize()
        .map_err(|error| TelemetryError::Collection(error.to_string()))?;

    let service_records = units.into_iter().filter_map(|unit| {
        let (
            name,
            _description,
            load_state,
            active_state,
            sub_state,
            _following,
            _path,
            _job_id,
            _job_type,
            _job_path,
        ) = unit;
        if !name.ends_with(".service") || load_state == "not-found" {
            return None;
        }
        let state = format!("{active_state}/{sub_state}");
        Some(ServiceSnapshot {
            manager: "systemd".to_owned(),
            name: name.chars().take(256).collect(),
            state: state.chars().take(64).collect(),
        })
    });
    Ok(bounded_service_records(
        service_records,
        MAX_SERVICE_EVENTS.saturating_sub(1),
    ))
}

fn service_capability(manager: &str, state: &str) -> ServiceSnapshot {
    ServiceSnapshot {
        manager: manager.to_owned(),
        name: "__capability__".to_owned(),
        state: state.to_owned(),
    }
}

#[cfg(target_os = "windows")]
fn platform_service_snapshots() -> Result<(Vec<ServiceSnapshot>, bool), TelemetryError> {
    match collect_windows_services() {
        Ok((services, truncated)) => {
            let mut snapshots = Vec::with_capacity(services.len().saturating_add(1));
            snapshots.push(service_capability(
                "windows-scm",
                windows_scm_capability_state(None, truncated),
            ));
            snapshots.extend(services);
            Ok((snapshots, truncated))
        }
        Err(error) => Ok((
            vec![service_capability(
                "windows-scm",
                windows_scm_capability_state(Some(error), false),
            )],
            false,
        )),
    }
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct ServiceStatusProcess {
    service_type: u32,
    current_state: u32,
    controls_accepted: u32,
    win32_exit_code: u32,
    service_specific_exit_code: u32,
    check_point: u32,
    wait_hint: u32,
    process_id: u32,
    service_flags: u32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct EnumServiceStatusProcessW {
    service_name: *mut u16,
    display_name: *mut u16,
    status: ServiceStatusProcess,
}

#[cfg(target_os = "windows")]
#[link(name = "advapi32")]
extern "system" {
    fn OpenSCManagerW(
        machine_name: *const u16,
        database_name: *const u16,
        desired_access: u32,
    ) -> *mut std::ffi::c_void;
    fn EnumServicesStatusExW(
        manager: *mut std::ffi::c_void,
        info_level: u32,
        service_type: u32,
        service_state: u32,
        services: *mut u8,
        buffer_size: u32,
        bytes_needed: *mut u32,
        services_returned: *mut u32,
        resume_handle: *mut u32,
        group_name: *const u16,
    ) -> i32;
    fn CloseServiceHandle(handle: *mut std::ffi::c_void) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn GetLastError() -> u32;
}

#[cfg(target_os = "windows")]
struct ServiceManagerHandle(*mut std::ffi::c_void);

#[cfg(target_os = "windows")]
impl Drop for ServiceManagerHandle {
    fn drop(&mut self) {
        unsafe {
            CloseServiceHandle(self.0);
        }
    }
}

#[cfg(target_os = "windows")]
fn collect_windows_services() -> Result<(Vec<ServiceSnapshot>, bool), u32> {
    const SC_MANAGER_ENUMERATE_SERVICE: u32 = 0x0004;
    const SC_ENUM_PROCESS_INFO: u32 = 0;
    const SERVICE_WIN32: u32 = 0x0030;
    const SERVICE_STATE_ALL: u32 = 0x0003;
    const ERROR_MORE_DATA: u32 = 234;
    const BUFFER_BYTES: usize = 256 * 1024;

    let manager = unsafe {
        OpenSCManagerW(
            std::ptr::null(),
            std::ptr::null(),
            SC_MANAGER_ENUMERATE_SERVICE,
        )
    };
    if manager.is_null() {
        return Err(unsafe { GetLastError() });
    }
    let manager = ServiceManagerHandle(manager);

    // u64 backing storage keeps the returned C structures correctly aligned.
    let mut storage = vec![0_u64; BUFFER_BYTES / std::mem::size_of::<u64>()];
    let mut bytes_needed = 0_u32;
    let mut services_returned = 0_u32;
    let mut resume_handle = 0_u32;
    let success = unsafe {
        EnumServicesStatusExW(
            manager.0,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            storage.as_mut_ptr().cast::<u8>(),
            BUFFER_BYTES as u32,
            &mut bytes_needed,
            &mut services_returned,
            &mut resume_handle,
            std::ptr::null(),
        )
    };
    let error = if success == 0 {
        unsafe { GetLastError() }
    } else {
        0
    };
    if success == 0 && error != ERROR_MORE_DATA {
        return Err(error);
    }

    let buffer_start = storage.as_ptr().cast::<u8>();
    let buffer_end = unsafe { buffer_start.add(BUFFER_BYTES) };
    let records = storage.as_ptr().cast::<EnumServiceStatusProcessW>();
    let mut services = Vec::with_capacity(MAX_SERVICE_EVENTS.saturating_sub(1));
    let mut truncated = error == ERROR_MORE_DATA || resume_handle != 0;

    for index in 0..services_returned as usize {
        if services.len() >= MAX_SERVICE_EVENTS.saturating_sub(1) {
            truncated = true;
            break;
        }
        let record = unsafe { &*records.add(index) };
        let Some(name) =
            (unsafe { read_service_name(record.service_name, buffer_start, buffer_end) })
        else {
            truncated = true;
            continue;
        };
        if name.is_empty() {
            continue;
        }
        services.push(ServiceSnapshot {
            manager: "windows-scm".to_owned(),
            name,
            state: windows_service_state(record.status.current_state).to_owned(),
        });
    }

    if services_returned as usize > services.len() {
        truncated = true;
    }
    let _ = bytes_needed;
    Ok((services, truncated))
}

#[cfg(target_os = "windows")]
unsafe fn read_service_name(
    pointer: *const u16,
    buffer_start: *const u8,
    buffer_end: *const u8,
) -> Option<String> {
    if pointer.is_null() {
        return None;
    }
    let address = pointer as usize;
    let start = buffer_start as usize;
    let end = buffer_end as usize;
    if address < start || address >= end || address % std::mem::align_of::<u16>() != 0 {
        return None;
    }
    let max_units = ((end - address) / std::mem::size_of::<u16>()).min(257);
    let units = unsafe { std::slice::from_raw_parts(pointer, max_units) };
    let terminator = units.iter().position(|unit| *unit == 0)?;
    if terminator > 256 {
        return None;
    }
    Some(String::from_utf16_lossy(&units[..terminator]))
}

#[cfg(target_os = "windows")]
fn windows_service_state(state: u32) -> &'static str {
    match state {
        1 => "stopped",
        2 => "start_pending",
        3 => "stop_pending",
        4 => "running",
        5 => "continue_pending",
        6 => "pause_pending",
        7 => "paused",
        _ => "unknown",
    }
}

#[derive(Debug, Clone)]
struct ProcessSnapshot {
    pid: u32,
    parent_pid: Option<u32>,
    name: String,
    status: String,
    cpu_usage_percent: Option<f64>,
    memory_bytes: Option<u64>,
    start_time_unix_seconds: Option<u64>,
}

#[cfg(target_os = "linux")]
fn platform_process_snapshots() -> Result<(Vec<ProcessSnapshot>, bool), TelemetryError> {
    let entries = std::fs::read_dir("/proc")
        .map_err(|error| TelemetryError::Collection(error.to_string()))?;
    let mut selected = BinaryHeap::<u32>::new();
    let mut total_seen = 0_usize;

    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
        else {
            continue;
        };
        total_seen = total_seen.saturating_add(1);
        selected.push(pid);
        if selected.len() > MAX_PROCESS_EVENTS {
            selected.pop();
        }
    }

    let truncated = total_seen > MAX_PROCESS_EVENTS;
    let mut pids: Vec<u32> = selected.into_iter().collect();
    pids.sort_unstable();

    let mut processes = Vec::with_capacity(pids.len());
    for pid in pids {
        let process_dir = std::path::Path::new("/proc").join(pid.to_string());
        let name = std::fs::read_to_string(process_dir.join("comm"))
            .unwrap_or_default()
            .trim()
            .chars()
            .take(128)
            .collect();
        let status_text = std::fs::read_to_string(process_dir.join("status")).unwrap_or_default();
        let mut parent_pid = None;
        let mut status = "unknown".to_owned();
        let mut memory_bytes = None;

        for line in status_text.lines() {
            if let Some(value) = line.strip_prefix("PPid:") {
                parent_pid = value.trim().parse::<u32>().ok();
            } else if let Some(value) = line.strip_prefix("State:") {
                status = value.trim().chars().take(64).collect();
            } else if let Some(value) = line.strip_prefix("VmRSS:") {
                let kib = value
                    .split_whitespace()
                    .next()
                    .and_then(|raw| raw.parse::<u64>().ok());
                memory_bytes = kib.map(|amount| amount.saturating_mul(1024));
            }
        }

        processes.push(ProcessSnapshot {
            pid,
            parent_pid,
            name,
            status,
            cpu_usage_percent: None,
            memory_bytes,
            start_time_unix_seconds: None,
        });
    }
    Ok((processes, truncated))
}

#[cfg(windows)]
#[repr(C)]
#[allow(dead_code)]
struct ProcessEntry32W {
    size: u32,
    usage_count: u32,
    process_id: u32,
    default_heap_id: usize,
    module_id: u32,
    thread_count: u32,
    parent_process_id: u32,
    base_priority: i32,
    flags: u32,
    executable_name: [u16; 260],
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, process_id: u32) -> *mut std::ffi::c_void;
    fn Process32FirstW(snapshot: *mut std::ffi::c_void, entry: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(snapshot: *mut std::ffi::c_void, entry: *mut ProcessEntry32W) -> i32;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
}

#[cfg(windows)]
struct ProcessSnapshotHandle(*mut std::ffi::c_void);

#[cfg(windows)]
impl Drop for ProcessSnapshotHandle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

#[cfg(windows)]
fn platform_process_snapshots() -> Result<(Vec<ProcessSnapshot>, bool), TelemetryError> {
    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    let invalid_handle = -1_isize as *mut c_void;
    let raw_handle = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if raw_handle == invalid_handle {
        return Err(TelemetryError::Collection(
            "CreateToolhelp32Snapshot failed".to_owned(),
        ));
    }
    let _handle = ProcessSnapshotHandle(raw_handle);

    let mut entry: ProcessEntry32W = unsafe { zeroed() };
    entry.size = size_of::<ProcessEntry32W>() as u32;
    if unsafe { Process32FirstW(raw_handle, &mut entry) } == 0 {
        return Ok((Vec::new(), false));
    }

    let mut processes = Vec::with_capacity(MAX_PROCESS_EVENTS);
    let mut truncated = false;
    loop {
        if processes.len() == MAX_PROCESS_EVENTS {
            truncated = true;
            break;
        }
        let name_end = entry
            .executable_name
            .iter()
            .position(|character| *character == 0)
            .unwrap_or(entry.executable_name.len());
        let name: String = String::from_utf16_lossy(&entry.executable_name[..name_end])
            .chars()
            .take(128)
            .collect();
        processes.push(ProcessSnapshot {
            pid: entry.process_id,
            parent_pid: (entry.parent_process_id != 0).then_some(entry.parent_process_id),
            name,
            status: "running".to_owned(),
            cpu_usage_percent: None,
            memory_bytes: None,
            start_time_unix_seconds: None,
        });
        entry.size = size_of::<ProcessEntry32W>() as u32;
        if unsafe { Process32NextW(raw_handle, &mut entry) } == 0 {
            break;
        }
    }
    processes.sort_by_key(|process| process.pid);
    Ok((processes, truncated))
}

#[cfg(not(any(target_os = "linux", windows)))]
fn platform_process_snapshots() -> Result<(Vec<ProcessSnapshot>, bool), TelemetryError> {
    Err(TelemetryError::UnsupportedPlatform)
}

#[cfg(target_os = "linux")]
fn process_collection_method() -> &'static str {
    "linux.procfs"
}

#[cfg(windows)]
fn process_collection_method() -> &'static str {
    "windows.toolhelp32"
}

fn network_collection_method() -> &'static str {
    if cfg!(windows) {
        "windows.iphlpapi.getiftable"
    } else {
        "linux.procfs.net_dev"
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
            name: name.chars().take(64).collect(),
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
    RefreshKind::nothing().with_memory(MemoryRefreshKind::everything())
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
    method: &str,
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
            method: method.to_owned(),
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

    #[test]
    fn network_counter_deltas_handle_wrap_and_reset() {
        assert_eq!(counter_delta(100, 150, 64), 50);
        assert_eq!(counter_delta(150, 10, 64), 10);
        assert_eq!(counter_delta(u32::MAX as u64 - 2, 3, 32), 6);
    }

    #[test]
    fn shared_host_fixture_deserializes_and_validates() {
        let fixture = include_str!("../../../../tests/fixtures/contracts/telemetry_host_v1.json");
        let event: TelemetryEvent = serde_json::from_str(fixture).unwrap();
        event.validate().unwrap();
        assert_eq!(event.event_type, "host.snapshot");
    }

    #[test]
    fn shared_process_and_network_fixtures_deserialize_and_validate() {
        let process =
            include_str!("../../../../tests/fixtures/contracts/telemetry_process_v1.json");
        let network =
            include_str!("../../../../tests/fixtures/contracts/telemetry_network_v1.json");
        let process_event: TelemetryEvent = serde_json::from_str(process).unwrap();
        let network_event: TelemetryEvent = serde_json::from_str(network).unwrap();
        process_event.validate().unwrap();
        network_event.validate().unwrap();
        assert_eq!(process_event.event_type, "process.snapshot");
        assert_eq!(network_event.event_type, "network_interface.snapshot");
    }

    #[test]
    fn bounded_service_records_enforce_limit_and_report_truncation() {
        let records = (0..300).map(|index| ServiceSnapshot {
            manager: "test".to_owned(),
            name: format!("service-{index}"),
            state: "running".to_owned(),
        });
        let (bounded, truncated) = bounded_service_records(records, 255);
        assert_eq!(bounded.len(), 255);
        assert!(truncated);

        let records = (0..255).map(|index| ServiceSnapshot {
            manager: "test".to_owned(),
            name: format!("service-{index}"),
            state: "running".to_owned(),
        });
        let (bounded, truncated) = bounded_service_records(records, 255);
        assert_eq!(bounded.len(), 255);
        assert!(!truncated);
    }

    #[test]
    fn platform_capability_states_are_explicit() {
        assert_eq!(systemd_capability_state(false, false, false), "unsupported");
        assert_eq!(systemd_capability_state(true, false, false), "unavailable");
        assert_eq!(systemd_capability_state(true, true, false), "available");
        assert_eq!(
            systemd_capability_state(true, true, true),
            "available-truncated"
        );
        assert_eq!(
            windows_scm_capability_state(Some(5), false),
            "permission-denied"
        );
        assert_eq!(
            windows_scm_capability_state(Some(1060), false),
            "unavailable"
        );
        assert_eq!(
            windows_scm_capability_state(None, true),
            "available-truncated"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn systemd_dbus_method_timeout_is_three_seconds() {
        assert_eq!(
            SYSTEMD_DBUS_METHOD_TIMEOUT,
            std::time::Duration::from_secs(3)
        );
    }

    #[test]
    fn service_capability_event_matches_telemetry_v1_contract() {
        let event = build_event(
            "service.snapshot",
            json!({
                "manager": "systemd",
                "name": "__capability__",
                "state": "unsupported",
            }),
            now_unix_ms(),
            None,
            "systemd.capability",
        )
        .unwrap();
        assert_eq!(event.event_type, "service.snapshot");
        assert!(event.validate().is_ok());
    }

    #[test]
    fn collector_emits_bounded_host_process_and_network_events() {
        let mut collector = TelemetryCollector::new();
        let batch = collector.collect(None).unwrap();
        assert!(serde_json::to_vec(&batch).unwrap().len() <= MAX_TELEMETRY_BATCH_BYTES);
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

    #[cfg(target_os = "linux")]
    #[test]
    fn service_capability_is_reported_without_fabricating_service_state() {
        let (services, truncated) = platform_service_snapshots().unwrap();
        assert!(!services.is_empty());
        let capability = services
            .iter()
            .find(|service| service.name == "__capability__")
            .unwrap();
        assert_eq!(capability.manager, "systemd");
        assert_eq!(capability.state == "available-truncated", truncated);
        assert!(matches!(
            capability.state.as_str(),
            "available" | "available-truncated" | "unsupported" | "unavailable"
        ));
        assert!(services
            .iter()
            .filter(|service| service.name != "__capability__")
            .all(|service| service.name.ends_with(".service")));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_scm_capability_is_reported_without_fabricating_service_state() {
        let (services, truncated) = platform_service_snapshots().unwrap();
        assert!(!services.is_empty());
        let capability = services
            .iter()
            .find(|service| service.name == "__capability__")
            .unwrap();
        assert_eq!(capability.manager, "windows-scm");
        assert!(matches!(
            capability.state.as_str(),
            "available" | "available-truncated" | "permission-denied" | "unavailable"
        ));
        assert_eq!(capability.state == "available-truncated", truncated);
        assert!(services
            .iter()
            .filter(|service| service.name != "__capability__")
            .all(|service| !service.name.is_empty()));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_service_states_are_normalized() {
        assert_eq!(windows_service_state(1), "stopped");
        assert_eq!(windows_service_state(4), "running");
        assert_eq!(windows_service_state(7), "paused");
        assert_eq!(windows_service_state(99), "unknown");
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
