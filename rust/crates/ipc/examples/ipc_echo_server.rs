use std::env;
use std::error::Error;
use std::io::{self, Write};
#[cfg(unix)]
use std::path::Path;

use dbsare_ipc::transport::LocalIpcServer;
use dbsare_ipc::{
    read_envelope_timeout, write_envelope_timeout, IpcEnvelope, MessageType, ENVELOPE_SCHEMA,
    SCHEMA_VERSION,
};

fn main() -> Result<(), Box<dyn Error>> {
    let address = env::args().nth(1).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "expected a local IPC address")
    })?;

    #[cfg(unix)]
    let server = LocalIpcServer::bind_unix(Path::new(&address))?;
    #[cfg(windows)]
    let server = LocalIpcServer::bind_windows(&address)?;

    println!("READY");
    io::stdout().flush()?;

    let mut stream = server.accept_authenticated()?;
    let request = read_envelope_timeout(&mut stream, std::time::Duration::from_secs(5))?;
    let response = IpcEnvelope {
        schema: ENVELOPE_SCHEMA.to_owned(),
        schema_version: SCHEMA_VERSION,
        message_id: request.message_id,
        correlation_id: request.correlation_id,
        message_type: MessageType::HealthResponse,
        payload: serde_json::json!({"status": "ok"}),
    };
    write_envelope_timeout(&mut stream, &response, std::time::Duration::from_secs(5))?;
    Ok(())
}
