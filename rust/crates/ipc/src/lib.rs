//! Versioned, bounded local IPC protocol primitives.

use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

use dbsare_foundation::is_uuid_v4;
use serde::{Deserialize, Serialize};

pub mod transport;

pub const ENVELOPE_SCHEMA: &str = "dbsare.ipc-envelope";
pub const SCHEMA_VERSION: u32 = 1;
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;
const FRAME_HEADER_BYTES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    HealthRequest,
    HealthResponse,
    Error,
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


pub fn read_frame_timeout<R: Read>(
    reader: &mut R,
    timeout: Duration,
) -> Result<Vec<u8>, IpcError> {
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
    let envelope: IpcEnvelope =
        serde_json::from_slice(&payload).map_err(IpcError::InvalidJson)?;
    envelope.validate()?;
    Ok(envelope)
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
    let mut offset = 0;
    while offset < buffer.len() {
        match reader.read(&mut buffer[offset..]) {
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
                return Err(IpcError::Io(io::Error::new(
                    io::ErrorKind::WriteZero,
                    "IPC peer stopped accepting frame bytes",
                )));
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
        let read_error = read_frame_timeout(
            &mut WouldBlockReader,
            Duration::from_millis(20),
        )
        .unwrap_err();
        assert!(matches!(
            read_error,
            IpcError::Io(ref error) if error.kind() == io::ErrorKind::TimedOut
        ));

        let write_error = write_frame_timeout(
            &mut WouldBlockWriter,
            b"{}",
            Duration::from_millis(20),
        )
        .unwrap_err();
        assert!(matches!(
            write_error,
            IpcError::Io(ref error) if error.kind() == io::ErrorKind::TimedOut
        ));
    }

}
