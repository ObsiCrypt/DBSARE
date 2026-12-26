//! OS-authenticated local IPC listeners for Linux and Windows.

use std::io;
use std::time::{Duration, Instant};

#[cfg(unix)]
use interprocess::local_socket::GenericFilePath;
#[cfg(windows)]
use interprocess::local_socket::GenericNamespaced;
use interprocess::local_socket::{prelude::*, ListenerNonblockingMode, ListenerOptions};

#[cfg(unix)]
use interprocess::os::unix::local_socket::ListenerOptionsExt as _;
#[cfg(windows)]
use interprocess::os::windows::local_socket::ListenerOptionsExt as _;

pub struct LocalIpcServer {
    listener: LocalSocketListener,
    #[cfg(unix)]
    expected_uid: u32,
}

impl LocalIpcServer {
    /// Bind a filesystem UDS beneath an existing private runtime directory.
    ///
    /// The parent must be owned by the current effective UID and inaccessible
    /// to group/other users. The socket itself is created with mode 0600.
    #[cfg(unix)]
    pub fn bind_unix(path: &std::path::Path) -> io::Result<Self> {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

        if !path.is_absolute() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Unix socket path must be absolute",
            ));
        }
        let parent = path.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "socket path requires a parent")
        })?;
        let metadata = std::fs::metadata(parent)?;
        if !metadata.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "socket parent must be a directory",
            ));
        }
        let parent_mode = metadata.permissions().mode() & 0o777;
        if parent_mode & 0o077 != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "socket parent must not grant group/other permissions",
            ));
        }

        let process_uid = std::fs::metadata("/proc/self")?.uid();
        if metadata.uid() != process_uid {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "socket parent must be owned by the current user",
            ));
        }
        if path.as_os_str().as_bytes().len() > 107 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Unix socket path exceeds the Linux sockaddr_un limit",
            ));
        }

        let name = path.to_fs_name::<GenericFilePath>()?;
        let listener = ListenerOptions::new()
            .name(name)
            .mode(0o600)
            .nonblocking(ListenerNonblockingMode::Both)
            .max_spin_time(Duration::from_millis(250))
            .create_sync()?;

        Ok(Self {
            listener,
            expected_uid: process_uid,
        })
    }

    /// Bind a Windows named pipe with a protected owner/System-only DACL.
    #[cfg(windows)]
    pub fn bind_windows(pipe_name: &str) -> io::Result<Self> {
        use interprocess::os::windows::security_descriptor::SecurityDescriptor;
        use widestring::U16CString;

        let name = pipe_name.to_ns_name::<GenericNamespaced>()?;
        let sddl = U16CString::from_str("D:P(A;;GA;;;OW)(A;;GA;;;SY)")
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        let descriptor = SecurityDescriptor::deserialize(&sddl)?;
        let listener = ListenerOptions::new()
            .name(name)
            .nonblocking(ListenerNonblockingMode::Both)
            .security_descriptor(descriptor)
            .create_sync()?;

        Ok(Self { listener })
    }

    /// Accept a peer only when the OS exposes the required identity evidence.
    /// Both the accept operation and subsequent stream I/O are time-bounded.
    pub fn accept_authenticated(&self) -> io::Result<LocalSocketStream> {
        self.accept_authenticated_timeout(Duration::from_secs(5))
    }

    pub fn accept_authenticated_timeout(&self, timeout: Duration) -> io::Result<LocalSocketStream> {
        let deadline = Instant::now() + timeout;
        let stream = loop {
            match self.listener.accept() {
                Ok(stream) => break stream,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "timed out waiting for local IPC peer",
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) => return Err(error),
            }
        };

        let credentials = stream.peer_creds()?;
        #[cfg(unix)]
        if credentials.euid() != Some(self.expected_uid) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "IPC peer UID does not match the service UID",
            ));
        }

        #[cfg(windows)]
        if credentials.pid().is_none() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Windows IPC peer PID evidence is unavailable",
            ));
        }

        Ok(stream)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn unix_listener_rejects_permissive_parent_directory() {
        use std::os::unix::fs::PermissionsExt;

        let root =
            std::env::temp_dir().join(format!("dbsare-ipc-permissive-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();

        let result = LocalIpcServer::bind_unix(&root.join("server.sock"));
        let error = match result {
            Err(error) => error,
            Ok(_) => panic!("permissive socket parent unexpectedly accepted"),
        };
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn unix_listener_binds_inside_private_directory() {
        use std::os::unix::fs::PermissionsExt;

        let root = std::env::temp_dir().join(format!("dbsare-ipc-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();

        let server = LocalIpcServer::bind_unix(&root.join("server.sock")).unwrap();
        let mode = std::fs::metadata(root.join("server.sock"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);

        drop(server);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn windows_listener_binds_named_pipe() {
        let name = format!("dbsare-ipc-test-{}", std::process::id());
        let _server = LocalIpcServer::bind_windows(&name).unwrap();
    }

    fn shared_fixture() -> crate::IpcEnvelope {
        serde_json::from_str(include_str!(
            "../../../../tests/fixtures/contracts/ipc_health_request_v1.json"
        ))
        .unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn unix_transport_authenticates_peer_and_round_trips_frame() {
        use std::os::unix::fs::PermissionsExt;

        let root =
            std::env::temp_dir().join(format!("dbsare-ipc-roundtrip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();

        let socket_path = root.join("server.sock");
        let server = LocalIpcServer::bind_unix(&socket_path).unwrap();
        let worker = std::thread::spawn(move || {
            let mut stream = server.accept_authenticated().unwrap();
            let request =
                crate::read_envelope_timeout(&mut stream, Duration::from_secs(1)).unwrap();
            crate::write_envelope_timeout(&mut stream, &request, Duration::from_secs(1)).unwrap();
        });

        let name = socket_path.to_fs_name::<GenericFilePath>().unwrap();
        let mut client = LocalSocketStream::connect(name).unwrap();
        let request = shared_fixture();
        crate::write_envelope(&mut client, &request).unwrap();
        assert_eq!(crate::read_envelope(&mut client).unwrap(), request);
        worker.join().unwrap();
        drop(client);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn windows_transport_applies_dacl_and_round_trips_frame() {
        let pipe_name = format!("dbsare-ipc-roundtrip-{}", std::process::id());
        let server = LocalIpcServer::bind_windows(&pipe_name).unwrap();
        let worker = std::thread::spawn(move || {
            let mut stream = server.accept_authenticated().unwrap();
            let request =
                crate::read_envelope_retry_empty_timeout(&mut stream, Duration::from_secs(1))
                    .unwrap();
            crate::write_envelope_timeout(&mut stream, &request, Duration::from_secs(1)).unwrap();
        });

        let name = pipe_name.to_ns_name::<GenericNamespaced>().unwrap();
        let mut client = LocalSocketStream::connect(name).unwrap();
        let request = shared_fixture();
        crate::write_envelope(&mut client, &request).unwrap();
        assert_eq!(
            crate::read_envelope_retry_empty_timeout(&mut client, Duration::from_secs(1)).unwrap(),
            request
        );
        worker.join().unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn unix_accept_times_out_without_a_peer() {
        use std::os::unix::fs::PermissionsExt;

        let root =
            std::env::temp_dir().join(format!("dbsare-ipc-accept-timeout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700)).unwrap();

        let server = LocalIpcServer::bind_unix(&root.join("server.sock")).unwrap();
        let started = Instant::now();
        let error = match server.accept_authenticated_timeout(Duration::from_millis(40)) {
            Err(error) => error,
            Ok(_) => panic!("accept unexpectedly succeeded without a peer"),
        };
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(1));
        drop(server);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn windows_accept_times_out_without_a_peer() {
        let name = format!("dbsare-ipc-accept-timeout-{}", std::process::id());
        let server = LocalIpcServer::bind_windows(&name).unwrap();
        let started = Instant::now();
        let error = match server.accept_authenticated_timeout(Duration::from_millis(40)) {
            Err(error) => error,
            Ok(_) => panic!("accept unexpectedly succeeded without a peer"),
        };
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(1));
    }
}
