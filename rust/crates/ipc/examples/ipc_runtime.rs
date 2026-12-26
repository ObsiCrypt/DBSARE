use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::time::Duration;

use dbsare_ipc::transport::LocalIpcServer;
use dbsare_ipc::{
    read_envelope_ack_timeout, read_envelope_timeout,
    write_envelope_timeout, IdempotencyCache,
    IpcEnvelope, IpcError, MessageType, ENVELOPE_SCHEMA, SCHEMA_VERSION,
};
#[cfg(windows)]
use dbsare_ipc::read_envelope_retry_empty_timeout;
#[cfg(windows)]
use dbsare_ipc::read_envelope_retry_empty_timeout;
use dbsare_telemetry::TelemetryCollector;

fn response_for(request: &IpcEnvelope, telemetry: &mut TelemetryCollector) -> IpcEnvelope {
    let (message_type, payload) = match request.message_type {
        MessageType::HealthRequest => (
            MessageType::HealthResponse,
            serde_json::json!({"status": "ok"}),
        ),
        MessageType::TelemetrySnapshotRequest => {
            match telemetry.collect(request.correlation_id.as_deref()) {
                Ok(batch) => match serde_json::to_value(batch) {
                    Ok(payload) => (MessageType::TelemetrySnapshotResponse, payload),
                    Err(_) => (
                        MessageType::Error,
                        serde_json::json!({"code": "telemetry_serialization_failed"}),
                    ),
                },
                Err(_) => (
                    MessageType::Error,
                    serde_json::json!({"code": "telemetry_unavailable"}),
                ),
            }
        }
        MessageType::ShutdownRequest => (
            MessageType::ShutdownResponse,
            serde_json::json!({"status": "stopping"}),
        ),
        _ => (
            MessageType::Error,
            serde_json::json!({"code": "unsupported_request"}),
        ),
    };
    IpcEnvelope {
        schema: ENVELOPE_SCHEMA.to_owned(),
        schema_version: SCHEMA_VERSION,
        message_id: request.message_id.clone(),
        correlation_id: request.correlation_id.clone(),
        message_type,
        payload,
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let address = env::args().nth(1).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "expected a local IPC address")
    })?;

    #[cfg(unix)]
    let server = LocalIpcServer::bind_unix(std::path::Path::new(&address))?;
    #[cfg(windows)]
    let server = LocalIpcServer::bind_windows(&address)?;

    println!("READY");
    io::stdout().flush()?;

    let mut idempotency = IdempotencyCache::new(1024, Duration::from_secs(60));
    let mut telemetry = TelemetryCollector::new();
    loop {
        let mut stream = match server.accept_authenticated_timeout(Duration::from_secs(3600)) {
            Ok(stream) => stream,
            Err(error) if error.kind() == io::ErrorKind::TimedOut => continue,
            Err(_) => continue,
        };

        #[cfg(windows)]
        let request_result = read_envelope_retry_empty_timeout(&mut stream, Duration::from_secs(5));
        #[cfg(unix)]
        let request_result = read_envelope_timeout(&mut stream, Duration::from_secs(5));
        let request = match request_result {
            Ok(request) => request,
            Err(IpcError::Io(error)) if error.kind() == io::ErrorKind::TimedOut => continue,
            Err(_) => continue,
        };

        let response = match idempotency.lookup(&request) {
            Ok(Some(cached)) => cached,
            Ok(None) => {
                let response = response_for(&request, &mut telemetry);
                idempotency.store(&request, &response)?;
                response
            }
            Err(IpcError::IdempotencyConflict) => IpcEnvelope {
                schema: ENVELOPE_SCHEMA.to_owned(),
                schema_version: SCHEMA_VERSION,
                message_id: request.message_id.clone(),
                correlation_id: request.correlation_id.clone(),
                message_type: MessageType::Error,
                payload: serde_json::json!({"code": "idempotency_conflict"}),
            },
            Err(error) => return Err(Box::new(error)),
        };

        let should_stop = response.message_type == MessageType::ShutdownResponse;
        write_envelope_timeout(&mut stream, &response, Duration::from_secs(5))?;

        if response.message_type == MessageType::TelemetrySnapshotResponse {
            // The client acknowledges only after reading the complete telemetry frame.
            let acknowledgement = read_envelope_ack_timeout(&mut stream, Duration::from_secs(5));
            let acknowledged = matches!(
                acknowledgement,
                Ok(ack)
                    if ack.message_type == MessageType::ResponseAck
                        && ack.message_id == response.message_id
                        && ack.correlation_id == response.correlation_id
            );
            if !acknowledged {
                continue;
            }
        }

        if should_stop {
            break;
        }
    }
    Ok(())
}
