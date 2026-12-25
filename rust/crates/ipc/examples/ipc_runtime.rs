use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::time::Duration;

use dbsare_ipc::transport::LocalIpcServer;
use dbsare_ipc::{
    read_envelope_timeout, write_envelope_timeout, IdempotencyCache, IpcEnvelope, IpcError,
    MessageType, ENVELOPE_SCHEMA, SCHEMA_VERSION,
};

fn response_for(request: &IpcEnvelope) -> (IpcEnvelope, bool) {
    let (message_type, payload, should_stop) = match request.message_type {
        MessageType::HealthRequest => (
            MessageType::HealthResponse,
            serde_json::json!({"status": "ok"}),
            false,
        ),
        MessageType::ShutdownRequest => (
            MessageType::ShutdownResponse,
            serde_json::json!({"status": "stopping"}),
            true,
        ),
        _ => (
            MessageType::Error,
            serde_json::json!({"code": "unsupported_request"}),
            false,
        ),
    };
    (
        IpcEnvelope {
            schema: ENVELOPE_SCHEMA.to_owned(),
            schema_version: SCHEMA_VERSION,
            message_id: request.message_id.clone(),
            correlation_id: request.correlation_id.clone(),
            message_type,
            payload,
        },
        should_stop,
    )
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
    loop {
        let mut stream = match server.accept_authenticated_timeout(Duration::from_secs(3600)) {
            Ok(stream) => stream,
            Err(error) if error.kind() == io::ErrorKind::TimedOut => continue,
            Err(error) => return Err(Box::new(error)),
        };

        let request = match read_envelope_timeout(&mut stream, Duration::from_secs(5)) {
            Ok(request) => request,
            Err(IpcError::Io(error)) if error.kind() == io::ErrorKind::TimedOut => continue,
            Err(_) => continue,
        };

        let should_stop = request.message_type == MessageType::ShutdownRequest;
        let response = match idempotency.lookup(&request) {
            Ok(Some(cached)) => cached,
            Ok(None) => {
                let (response, _) = response_for(&request);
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

        write_envelope_timeout(&mut stream, &response, Duration::from_secs(5))?;
        if should_stop {
            break;
        }
    }
    Ok(())
}
