//! Versioned, bounded local IPC protocol primitives.

use std::collections::{HashMap, VecDeque};
use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

use dbsare_foundation::is_uuid_v4;
use serde::{Deserialize, Serialize};

pub mod transport;

pub const ENVELOPE_SCHEMA: &str = "dbsare.ipc-envelope";
pub const SCHEMA_VERSION: u32 = 1;
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;
pub const MAX_IDEMPOTENCY_CACHE_BYTES: usize = 4 * 1024 * 1024;
const FRAME_HEADER_BYTES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    HealthRequest,
    HealthResponse,
    Error,
    ShutdownRequest,
    ShutdownResponse,
    TelemetrySnapshotRequest,
    TelemetrySnapshotResponse,
    ResponseAck,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpcEnvelope {
    pub schema: String,
    pub schema_version: u32,
    pub message_id: String,
    pub correlation_id: Option<String>,
    pub message_type: MessageType,
    pub payload: serde_json::Value,
}

impl IpcEnvelope {
    pub fn validate(&self) -> Result<(), IpcError> {
        if self.schema != ENVELOPE_SCHEMA {
            return Err(IpcError::InvalidSchema);
        }
        if self.schema_version != SCHEMA_VERSION {
            return Err(IpcError::UnsupportedVersion(self.schema_version));
        }
        if !is_uuid_v4(&self.message_id) {
            return Err(IpcError::InvalidMessageId);
        }
        if self
            .correlation_id
            .as_deref()
            .is_some_and(|value| !is_uuid_v4(value))
        {
            return Err(IpcError::InvalidCorrelationId);
        }
        if !self.payload.is_object() {
            return Err(IpcError::PayloadMustBeObject);
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum IpcError {
    Io(io::Error),
    EmptyFrame,
    FrameTooLarge(usize),
    InvalidJson(serde_json::Error),
    InvalidSchema,
    UnsupportedVersion(u32),
    InvalidMessageId,
    InvalidCorrelationId,
    PayloadMustBeObject,
    IdempotencyConflict,
    IdempotencyCacheDisabled,
    IdempotencyEntryTooLarge,
}

impl std::fmt::Display for IpcError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "IPC I/O error: {error}"),
            Self::EmptyFrame => write!(formatter, "IPC frame cannot be empty"),
            Self::FrameTooLarge(length) => {
                write!(
                    formatter,
                    "IPC frame exceeds {MAX_FRAME_BYTES} bytes: {length}"
                )
            }
            Self::InvalidJson(error) => write!(formatter, "invalid IPC JSON: {error}"),
            Self::InvalidSchema => write!(formatter, "invalid IPC envelope schema"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported IPC schema version: {version}")
            }
            Self::InvalidMessageId => write!(formatter, "message_id must be a canonical UUIDv4"),
            Self::InvalidCorrelationId => {
                write!(formatter, "correlation_id must be a canonical UUIDv4")
            }
            Self::PayloadMustBeObject => write!(formatter, "IPC payload must be a JSON object"),
            Self::IdempotencyConflict => {
                write!(formatter, "message_id was reused with a different request")
            }
            Self::IdempotencyCacheDisabled => write!(
                formatter,
                "idempotency cache capacity must be greater than zero"
            ),
            Self::IdempotencyEntryTooLarge => write!(
                formatter,
                "idempotency request/response entry exceeds the bounded cache byte budget"
            ),
        }
    }
}

impl std::error::Error for IpcError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::InvalidJson(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for IpcError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

struct CacheEntry {
    request_fingerprint: Vec<u8>,
    response: IpcEnvelope,
    inserted_at: Instant,
    entry_size: usize,
}

/// Bounded, process-local idempotency cache for request/response operations.
pub struct IdempotencyCache {
    capacity: usize,
    ttl: Duration,
    entries: HashMap<String, CacheEntry>,
    insertion_order: VecDeque<String>,
    current_bytes: usize,
}

impl IdempotencyCache {
    pub fn new(capacity: usize, ttl: Duration) -> Self {
        Self {
            capacity,
            ttl,
            entries: HashMap::new(),
            insertion_order: VecDeque::new(),
            current_bytes: 0,
        }
    }

    pub fn lookup(&mut self, request: &IpcEnvelope) -> Result<Option<IpcEnvelope>, IpcError> {
        request.validate()?;
        self.purge_expired();
        let fingerprint = serde_json::to_vec(request).map_err(IpcError::InvalidJson)?;
        match self.entries.get(&request.message_id) {
            Some(entry) if entry.request_fingerprint == fingerprint => {
                Ok(Some(entry.response.clone()))
            }
            Some(_) => Err(IpcError::IdempotencyConflict),
            None => Ok(None),
        }
    }

    pub fn store(&mut self, request: &IpcEnvelope, response: &IpcEnvelope) -> Result<(), IpcError> {
        request.validate()?;
        response.validate()?;
        if self.capacity == 0 {
            return Err(IpcError::IdempotencyCacheDisabled);
        }
        if request.message_id != response.message_id
            || request.correlation_id != response.correlation_id
        {
            return Err(IpcError::IdempotencyConflict);
        }

        self.purge_expired();
        let fingerprint = serde_json::to_vec(request).map_err(IpcError::InvalidJson)?;
        let response_size = serde_json::to_vec(response)
            .map_err(IpcError::InvalidJson)?
            .len();
        let entry_size = fingerprint.len().saturating_add(response_size);
        if entry_size > MAX_IDEMPOTENCY_CACHE_BYTES {
            return Err(IpcError::IdempotencyEntryTooLarge);
        }
        if let Some(existing) = self.entries.get(&request.message_id) {
            return if existing.request_fingerprint == fingerprint {
                Ok(())
            } else {
                Err(IpcError::IdempotencyConflict)
            };
        }

        while self.entries.len() >= self.capacity
            || self.current_bytes + entry_size > MAX_IDEMPOTENCY_CACHE_BYTES
        {
            if let Some(oldest) = self.insertion_order.pop_front() {
                if let Some(removed) = self.entries.remove(&oldest) {
                    self.current_bytes = self.current_bytes.saturating_sub(removed.entry_size);
                }
            } else {
                break;
            }
        }

        self.insertion_order.push_back(request.message_id.clone());
        self.current_bytes += entry_size;
        self.entries.insert(
            request.message_id.clone(),
            CacheEntry {
                request_fingerprint: fingerprint,
                response: response.clone(),
                inserted_at: Instant::now(),
                entry_size,
            },
        );
        Ok(())
    }

    pub fn len(&mut self) -> usize {
        self.purge_expired();
        self.entries.len()
    }

    pub fn is_empty(&mut self) -> bool {
        self.len() == 0
    }

    fn purge_expired(&mut self) {
        let now = Instant::now();
        while let Some(oldest) = self.insertion_order.front() {
            let expired = self
                .entries
                .get(oldest)
                .map(|entry| now.duration_since(entry.inserted_at) >= self.ttl)
                .unwrap_or(true);
            if !expired {
                break;
            }
            if let Some(key) = self.insertion_order.pop_front() {
                if let Some(removed) = self.entries.remove(&key) {
                    self.current_bytes = self.current_bytes.saturating_sub(removed.entry_size);
                }
            }
        }
    }
}

pub fn read_frame<R: Read>(reader: &mut R) -> Result<Vec<u8>, IpcError> {
    let mut header = [0_u8; FRAME_HEADER_BYTES];
    reader.read_exact(&mut header)?;
    let length = u32::from_be_bytes(header) as usize;
    validate_frame_length(length)?;
    let mut payload = vec![0_u8; length];
    reader.read_exact(&mut payload)?;
    Ok(payload)
}

pub fn write_frame<W: Write>(writer: &mut W, payload: &[u8]) -> Result<(), IpcError> {
    validate_frame_length(payload.len())?;
    let length =
        u32::try_from(payload.len()).map_err(|_| IpcError::FrameTooLarge(payload.len()))?;
    writer.write_all(&length.to_be_bytes())?;
    writer.write_all(payload)?;
    writer.flush()?;
    Ok(())
}

pub fn read_envelope<R: Read>(reader: &mut R) -> Result<IpcEnvelope, IpcError> {
    let payload = read_frame(reader)?;
    let envelope: IpcEnvelope = serde_json::from_slice(&payload).map_err(IpcError::InvalidJson)?;
    envelope.validate()?;
    Ok(envelope)
}

pub fn write_envelope<W: Write>(writer: &mut W, envelope: &IpcEnvelope) -> Result<(), IpcError> {
    envelope.validate()?;
    let payload = serde_json::to_vec(envelope).map_err(IpcError::InvalidJson)?;
    write_frame(writer, &payload)
}

pub fn read_frame_timeout<R: Read>(reader: &mut R, timeout: Duration) -> Result<Vec<u8>, IpcError> {
    let deadline = Instant::now() + timeout;
    let mut header = [0_u8; FRAME_HEADER_BYTES];
    read_exact_until(reader, &mut header, deadline)?;
    let length = u32::from_be_bytes(header) as usize;
    validate_frame_length(length)?;
    let mut payload = vec![0_u8; length];
    read_exact_until(reader, &mut payload, deadline)?;
    Ok(payload)
}

pub fn write_frame_timeout<W: Write>(
    writer: &mut W,
    payload: &[u8],
    timeout: Duration,
) -> Result<(), IpcError> {
    validate_frame_length(payload.len())?;
    let deadline = Instant::now() + timeout;
    let length =
        u32::try_from(payload.len()).map_err(|_| IpcError::FrameTooLarge(payload.len()))?;
    write_all_until(writer, &length.to_be_bytes(), deadline)?;
    write_all_until(writer, payload, deadline)?;
    writer.flush()?;
    Ok(())
}

pub fn read_envelope_timeout<R: Read>(
    reader: &mut R,
    timeout: Duration,
) -> Result<IpcEnvelope, IpcError> {
    let payload = read_frame_timeout(reader, timeout)?;
    let envelope: IpcEnvelope = serde_json::from_slice(&payload).map_err(IpcError::InvalidJson)?;
    envelope.validate()?;
    Ok(envelope)
}

/// Read a response-drain acknowledgement from a nonblocking local IPC stream.
/// Some Windows named-pipe implementations report a temporary empty read as
/// `Ok(0)`; unlike normal frame reads, this control read retries until timeout.
pub fn read_envelope_retry_empty_timeout<R: Read>(
    reader: &mut R,
    timeout: Duration,
) -> Result<IpcEnvelope, IpcError> {
    let deadline = Instant::now() + timeout;
    let mut header = [0_u8; FRAME_HEADER_BYTES];
    read_exact_until_mode(reader, &mut header, deadline, true)?;
    let length = u32::from_be_bytes(header) as usize;
    validate_frame_length(length)?;
    let mut payload = vec![0_u8; length];
    read_exact_until_mode(reader, &mut payload, deadline, true)?;
    let envelope: IpcEnvelope = serde_json::from_slice(&payload).map_err(IpcError::InvalidJson)?;
    envelope.validate()?;
    Ok(envelope)
}

/// Read an acknowledgement while tolerating transient empty reads from local IPC.
pub fn read_envelope_ack_timeout<R: Read>(
    reader: &mut R,
    timeout: Duration,
) -> Result<IpcEnvelope, IpcError> {
    read_envelope_retry_empty_timeout(reader, timeout)
}

pub fn write_envelope_timeout<W: Write>(
    writer: &mut W,
    envelope: &IpcEnvelope,
    timeout: Duration,
) -> Result<(), IpcError> {
    envelope.validate()?;
    let payload = serde_json::to_vec(envelope).map_err(IpcError::InvalidJson)?;
    write_frame_timeout(writer, &payload, timeout)
}

fn read_exact_until<R: Read>(
    reader: &mut R,
    buffer: &mut [u8],
    deadline: Instant,
) -> Result<(), IpcError> {
    read_exact_until_mode(reader, buffer, deadline, false)
}

fn read_exact_until_mode<R: Read>(
    reader: &mut R,
    buffer: &mut [u8],
    deadline: Instant,
    retry_empty_reads: bool,
) -> Result<(), IpcError> {
    let mut offset = 0;
    while offset < buffer.len() {
        match reader.read(&mut buffer[offset..]) {
            Ok(0) if retry_empty_reads => {
                if Instant::now() >= deadline {
                    return Err(IpcError::Io(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "IPC acknowledgement read timed out",
                    )));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok(0) => {
                return Err(IpcError::Io(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "IPC peer disconnected during a frame",
                )));
            }
            Ok(read) => offset += read,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                if Instant::now() >= deadline {
                    return Err(IpcError::Io(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "IPC frame read timed out",
                    )));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(error) => return Err(IpcError::Io(error)),
        }
    }
    Ok(())
}

fn write_all_until<W: Write>(
    writer: &mut W,
    buffer: &[u8],
    deadline: Instant,
) -> Result<(), IpcError> {
    let mut offset = 0;
    while offset < buffer.len() {
        match writer.write(&buffer[offset..]) {
            Ok(0) => {
                if Instant::now() >= deadline {
                    return Err(IpcError::Io(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "IPC frame write timed out under backpressure",
                    )));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok(written) => offset += written,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                if Instant::now() >= deadline {
                    return Err(IpcError::Io(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "IPC frame write timed out",
                    )));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(error) => return Err(IpcError::Io(error)),
        }
    }
    Ok(())
}

fn validate_frame_length(length: usize) -> Result<(), IpcError> {
    if length == 0 {
        return Err(IpcError::EmptyFrame);
    }
    if length > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(length));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn fixture() -> IpcEnvelope {
        serde_json::from_str(include_str!(
            "../../../../tests/fixtures/contracts/ipc_health_request_v1.json"
        ))
        .unwrap()
    }

    struct ZeroThenWriter {
        remaining_zero_writes: usize,
        output: Vec<u8>,
    }

    impl Write for ZeroThenWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            if self.remaining_zero_writes > 0 {
                self.remaining_zero_writes -= 1;
                return Ok(0);
            }
            self.output.extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct EmptyThenReader {
        remaining_empty_reads: usize,
        inner: std::io::Cursor<Vec<u8>>,
    }

    impl Read for EmptyThenReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.remaining_empty_reads > 0 {
                self.remaining_empty_reads -= 1;
                return Ok(0);
            }
            self.inner.read(buffer)
        }
    }

    #[test]
    fn acknowledgement_reader_retries_transient_empty_reads() {
        let acknowledgement = IpcEnvelope {
            schema: ENVELOPE_SCHEMA.to_owned(),
            schema_version: SCHEMA_VERSION,
            message_id: "123e4567-e89b-42d3-a456-426614174000".to_owned(),
            correlation_id: None,
            message_type: MessageType::ResponseAck,
            payload: serde_json::json!({}),
        };
        let mut frame = Vec::new();
        write_envelope_timeout(&mut frame, &acknowledgement, Duration::from_secs(1)).unwrap();
        let mut reader = EmptyThenReader {
            remaining_empty_reads: 3,
            inner: std::io::Cursor::new(frame),
        };

        let decoded = read_envelope_ack_timeout(&mut reader, Duration::from_secs(1)).unwrap();
        assert_eq!(decoded, acknowledgement);
    }

    #[test]
    fn acknowledgement_reader_times_out_if_stream_stays_empty() {
        struct EmptyReader;
        impl Read for EmptyReader {
            fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
                Ok(0)
            }
        }

        let error =
            read_envelope_ack_timeout(&mut EmptyReader, Duration::from_millis(5)).unwrap_err();
        assert!(matches!(
            error,
            IpcError::Io(ref io_error) if io_error.kind() == io::ErrorKind::TimedOut
        ));
    }

    #[test]
    fn frame_writer_retries_zero_byte_backpressure_until_deadline() {
        let mut writer = ZeroThenWriter {
            remaining_zero_writes: 3,
            output: Vec::new(),
        };
        write_all_until(
            &mut writer,
            b"telemetry-frame",
            Instant::now() + Duration::from_secs(1),
        )
        .unwrap();
        assert_eq!(writer.output, b"telemetry-frame");
    }

    #[test]
    fn frame_writer_times_out_when_zero_byte_backpressure_never_clears() {
        let mut writer = ZeroThenWriter {
            remaining_zero_writes: usize::MAX,
            output: Vec::new(),
        };
        let error = write_all_until(
            &mut writer,
            b"telemetry-frame",
            Instant::now() + Duration::from_millis(5),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            IpcError::Io(ref io_error) if io_error.kind() == io::ErrorKind::TimedOut
        ));
    }

    #[test]
    fn telemetry_message_types_use_stable_snake_case_names() {
        assert_eq!(
            serde_json::to_string(&MessageType::TelemetrySnapshotRequest).unwrap(),
            "\"telemetry_snapshot_request\""
        );
        assert_eq!(
            serde_json::to_string(&MessageType::TelemetrySnapshotResponse).unwrap(),
            "\"telemetry_snapshot_response\""
        );
        assert_eq!(
            serde_json::to_string(&MessageType::ResponseAck).unwrap(),
            "\"response_ack\""
        );
    }

    #[test]
    fn shared_fixture_validates_and_round_trips() {
        let expected = fixture();
        let mut stream = Cursor::new(Vec::new());
        write_envelope(&mut stream, &expected).unwrap();
        stream.set_position(0);
        assert_eq!(read_envelope(&mut stream).unwrap(), expected);
    }

    #[test]
    fn rejects_empty_and_oversized_frames() {
        let mut empty = Cursor::new(0_u32.to_be_bytes().to_vec());
        assert!(matches!(read_frame(&mut empty), Err(IpcError::EmptyFrame)));

        let mut oversized = Cursor::new(((MAX_FRAME_BYTES + 1) as u32).to_be_bytes().to_vec());
        assert!(matches!(
            read_frame(&mut oversized),
            Err(IpcError::FrameTooLarge(_))
        ));
    }

    #[test]
    fn rejects_invalid_json_and_truncated_frames() {
        let mut invalid = Vec::new();
        write_frame(&mut invalid, b"{").unwrap();
        assert!(matches!(
            read_envelope(&mut Cursor::new(invalid)),
            Err(IpcError::InvalidJson(_))
        ));

        let mut truncated = Cursor::new([0, 0, 0, 5, b'{', b'}']);
        assert!(matches!(read_frame(&mut truncated), Err(IpcError::Io(_))));
    }

    #[test]
    fn rejects_unsupported_version_and_invalid_identifiers() {
        let mut value = fixture();
        value.schema_version = 2;
        assert!(matches!(
            value.validate(),
            Err(IpcError::UnsupportedVersion(2))
        ));

        let mut value = fixture();
        value.message_id = "not-a-uuid".to_owned();
        assert!(matches!(value.validate(), Err(IpcError::InvalidMessageId)));

        let mut value = fixture();
        value.correlation_id = Some("not-a-uuid".to_owned());
        assert!(matches!(
            value.validate(),
            Err(IpcError::InvalidCorrelationId)
        ));
    }

    #[test]
    fn rejects_non_object_payloads() {
        let mut value = fixture();
        value.payload = serde_json::json!([]);
        assert!(matches!(
            value.validate(),
            Err(IpcError::PayloadMustBeObject)
        ));
    }

    struct WouldBlockReader;

    impl Read for WouldBlockReader {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::WouldBlock))
        }
    }

    struct WouldBlockWriter;

    impl Write for WouldBlockWriter {
        fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::WouldBlock))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn nonblocking_frame_io_obeys_absolute_deadlines() {
        let read_error =
            read_frame_timeout(&mut WouldBlockReader, Duration::from_millis(20)).unwrap_err();
        assert!(matches!(
            read_error,
            IpcError::Io(ref error) if error.kind() == io::ErrorKind::TimedOut
        ));

        let write_error =
            write_frame_timeout(&mut WouldBlockWriter, b"{}", Duration::from_millis(20))
                .unwrap_err();
        assert!(matches!(
            write_error,
            IpcError::Io(ref error) if error.kind() == io::ErrorKind::TimedOut
        ));
    }

    #[test]
    fn idempotency_cache_returns_same_response_for_same_request() {
        let request = fixture();
        let response = IpcEnvelope {
            schema: ENVELOPE_SCHEMA.to_owned(),
            schema_version: SCHEMA_VERSION,
            message_id: request.message_id.clone(),
            correlation_id: request.correlation_id.clone(),
            message_type: MessageType::HealthResponse,
            payload: serde_json::json!({"status": "ok"}),
        };
        let mut cache = IdempotencyCache::new(2, Duration::from_secs(60));

        assert!(cache.lookup(&request).unwrap().is_none());
        cache.store(&request, &response).unwrap();
        assert_eq!(cache.lookup(&request).unwrap(), Some(response));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn idempotency_cache_rejects_reused_id_with_different_payload() {
        let request = fixture();
        let response = IpcEnvelope {
            schema: ENVELOPE_SCHEMA.to_owned(),
            schema_version: SCHEMA_VERSION,
            message_id: request.message_id.clone(),
            correlation_id: request.correlation_id.clone(),
            message_type: MessageType::HealthResponse,
            payload: serde_json::json!({"status": "ok"}),
        };
        let mut cache = IdempotencyCache::new(2, Duration::from_secs(60));
        cache.store(&request, &response).unwrap();

        let mut conflicting = request.clone();
        conflicting.payload = serde_json::json!({"request": "different"});
        assert!(matches!(
            cache.lookup(&conflicting),
            Err(IpcError::IdempotencyConflict)
        ));
    }

    #[test]
    fn idempotency_cache_is_bounded_and_expires_entries() {
        let mut cache = IdempotencyCache::new(1, Duration::from_millis(10));
        let first = fixture();
        let first_response = IpcEnvelope {
            schema: ENVELOPE_SCHEMA.to_owned(),
            schema_version: SCHEMA_VERSION,
            message_id: first.message_id.clone(),
            correlation_id: first.correlation_id.clone(),
            message_type: MessageType::HealthResponse,
            payload: serde_json::json!({"status": "ok"}),
        };
        cache.store(&first, &first_response).unwrap();

        let mut second = fixture();
        second.message_id = "123e4567-e89b-42d3-a456-426614174099".to_owned();
        let second_response = IpcEnvelope {
            schema: ENVELOPE_SCHEMA.to_owned(),
            schema_version: SCHEMA_VERSION,
            message_id: second.message_id.clone(),
            correlation_id: second.correlation_id.clone(),
            message_type: MessageType::HealthResponse,
            payload: serde_json::json!({"status": "ok"}),
        };
        cache.store(&second, &second_response).unwrap();
        assert_eq!(cache.len(), 1);
        assert!(cache.lookup(&first).unwrap().is_none());

        std::thread::sleep(Duration::from_millis(15));
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn idempotency_cache_enforces_total_response_byte_budget() {
        let request = fixture();
        let response = IpcEnvelope {
            schema: ENVELOPE_SCHEMA.to_owned(),
            schema_version: SCHEMA_VERSION,
            message_id: request.message_id.clone(),
            correlation_id: request.correlation_id.clone(),
            message_type: MessageType::HealthResponse,
            payload: serde_json::json!({"data": "x".repeat(MAX_IDEMPOTENCY_CACHE_BYTES)}),
        };
        let mut cache = IdempotencyCache::new(10, Duration::from_secs(60));
        assert!(matches!(
            cache.store(&request, &response),
            Err(IpcError::IdempotencyEntryTooLarge)
        ));
        assert!(cache.is_empty());
    }
}
