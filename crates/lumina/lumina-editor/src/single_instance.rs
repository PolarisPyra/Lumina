//! Single-instance IPC so opening a saved `.mgxc` (or `.ugc`/`.sus`) file from the desktop or
//! command line loads it into the existing Lumina window instead of spawning a new window.
//!
//! Explicit `File > New window` launches pass window position flags with no chart argument, so
//! they bypass forwarding and open a separate window without stealing the primary instance's
//! socket.

// Rust guideline compliant 2026-10-09

use std::path::{Path, PathBuf};

use crate::command_line::CommandLine;

/// Returns the chart path to forward to an already-running instance, if any.
///
/// Forwarding applies when a chart path is given without explicit `File > New window` position
/// flags.
pub(crate) fn should_forward(line: &CommandLine) -> Option<&Path> {
    if line.position.is_some() {
        None
    } else {
        line.chart.as_deref()
    }
}

/// Resolves `path` against the current working directory when it is relative, so the running
/// instance opens the right file even if its own working directory differs.
pub(crate) fn absolutize(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().map_or_else(|_| path.to_path_buf(), |current_directory| current_directory.join(path))
    }
}

/// Sends `path` to an already-running Lumina instance on the default socket.
///
/// Returns `true` only when the running instance acknowledged receipt.
pub(crate) fn try_forward_open(path: &Path) -> bool {
    #[cfg(unix)]
    {
        try_forward_open_at(&default_socket_path(), path)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

/// Binds the default single-instance listener socket unless a live instance already owns it.
pub(crate) fn bind_default() -> Option<Listener> {
    #[cfg(unix)]
    {
        Listener::bind_at(default_socket_path())
    }
    #[cfg(not(unix))]
    {
        None
    }
}

#[cfg(unix)]
mod unix {
    use std::ffi::OsString;
    use std::fs;
    use std::io::{self, Read as _, Write as _};
    use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use crate::settings;

    /// Socket file name inside `$XDG_RUNTIME_DIR` (or Lumina's data dir).
    const SOCKET_NAME: &str = "lumina.sock";
    /// Upper bound on an IPC path payload (64 KiB) to guard against corrupt streams.
    const MAX_PATH_BYTES: usize = 64 * 1024;
    /// Short I/O timeout so a hung peer can never stall startup or the listener thread.
    const IO_TIMEOUT: Duration = Duration::from_secs(2);
    /// Single-byte acknowledgement sent once the path has been queued.
    const ACKNOWLEDGE: u8 = 1;

    /// Default per-user socket path: `$XDG_RUNTIME_DIR/lumina.sock`, falling back to
    /// Lumina's config directory (never `/tmp`).
    pub(super) fn default_socket_path() -> PathBuf {
        if let Some(directory) = std::env::var_os("XDG_RUNTIME_DIR").filter(|directory| !directory.is_empty()) {
            return PathBuf::from(directory).join(SOCKET_NAME);
        }
        settings::data_directory().join(SOCKET_NAME)
    }

    /// Sends `path` to a listener bound at `socket_path`, returning `true` once acknowledged.
    pub(super) fn try_forward_open_at(socket_path: &Path, path: &Path) -> bool {
        let Ok(mut stream) = UnixStream::connect(socket_path) else {
            return false;
        };
        let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
        let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
        let bytes = path.as_os_str().as_bytes();
        let Ok(length) = u32::try_from(bytes.len()) else {
            return false;
        };
        if bytes.is_empty() || bytes.len() > MAX_PATH_BYTES {
            return false;
        }
        if stream.write_all(&length.to_le_bytes()).is_err() || stream.write_all(bytes).is_err() {
            return false;
        }
        let mut acknowledge = [0u8; 1];
        stream.read_exact(&mut acknowledge).is_ok() && acknowledge[0] == ACKNOWLEDGE
    }

    /// A bound single-instance listener waiting to be started by the main window.
    #[derive(Debug)]
    pub(crate) struct Listener {
        socket: UnixListener,
        path: PathBuf,
    }

    /// Removes the socket file when the primary window exits.
    #[derive(Debug)]
    pub(crate) struct SocketGuard {
        path: Option<PathBuf>,
    }

    impl SocketGuard {
        /// Removes the socket file immediately if it has not already been removed.
        pub(crate) fn cleanup(&mut self) {
            if let Some(path) = self.path.take() {
                let _ = fs::remove_file(path);
            }
        }
    }

    impl Drop for SocketGuard {
        fn drop(&mut self) {
            self.cleanup();
        }
    }

    impl Listener {
        /// Binds `socket_path` unless a live instance is already listening on it.
        ///
        /// A stale socket file left behind by a crashed process is removed and replaced.
        pub(super) fn bind_at(socket_path: PathBuf) -> Option<Self> {
            if let Some(parent) = socket_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match UnixListener::bind(&socket_path) {
                Ok(socket) => Some(Self {
                    socket,
                    path: socket_path,
                }),
                Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
                    // If a live instance answers, keep its socket untouched (e.g. New window).
                    if UnixStream::connect(&socket_path).is_ok() {
                        return None;
                    }
                    let _ = fs::remove_file(&socket_path);
                    UnixListener::bind(&socket_path).ok().map(|socket| Self {
                        socket,
                        path: socket_path,
                    })
                }
                Err(_) => None,
            }
        }

        /// Starts a background thread that receives open-file requests and forwards them over the
        /// returned channel.
        pub(crate) fn start(self) -> (mpsc::Receiver<PathBuf>, SocketGuard) {
            let (tx, rx) = mpsc::channel();
            let guard = SocketGuard {
                path: Some(self.path),
            };
            let socket = self.socket;
            let _ = thread::Builder::new()
                .name("lumina-ipc".into())
                .spawn(move || {
                    for incoming in socket.incoming() {
                        let Ok(mut stream) = incoming else {
                            break;
                        };
                        let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
                        let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
                        let Some(path) = read_path(&mut stream) else {
                            continue;
                        };
                        if tx.send(path).is_err() {
                            break;
                        }
                        let _ = stream.write_all(&[ACKNOWLEDGE]);
                    }
                });
            (rx, guard)
        }
    }

    fn read_path(stream: &mut UnixStream) -> Option<PathBuf> {
        let mut header = [0u8; 4];
        stream.read_exact(&mut header).ok()?;
        let length = usize::try_from(u32::from_le_bytes(header)).ok()?;
        if length == 0 || length > MAX_PATH_BYTES {
            return None;
        }
        let mut buffer = vec![0u8; length];
        stream.read_exact(&mut buffer).ok()?;
        Some(PathBuf::from(OsString::from_vec(buffer)))
    }
}

#[cfg(unix)]
pub(crate) use unix::{Listener, SocketGuard};
#[cfg(unix)]
use unix::{default_socket_path, try_forward_open_at};

#[cfg(not(unix))]
mod fallback {
    use std::path::PathBuf;
    use std::sync::mpsc;

    #[derive(Debug)]
    pub(crate) struct Listener;

    #[derive(Debug)]
    pub(crate) struct SocketGuard;

    impl SocketGuard {
        pub(crate) fn cleanup(&mut self) {}
    }

    impl Listener {
        pub(crate) fn start(self) -> (mpsc::Receiver<PathBuf>, SocketGuard) {
            let (_tx, rx) = mpsc::channel();
            (rx, SocketGuard)
        }
    }
}

#[cfg(not(unix))]
pub(crate) use fallback::{Listener, SocketGuard};

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{CommandLine, should_forward};

    #[test]
    fn should_forward_only_for_chart_without_new_window_position() {
        let chart_only = CommandLine {
            chart: Some(PathBuf::from("song.mgxc")),
            position: None,
        };
        assert_eq!(should_forward(&chart_only), Some(Path::new("song.mgxc")));

        let no_arguments = CommandLine {
            chart: None,
            position: None,
        };
        assert_eq!(should_forward(&no_arguments), None);

        let new_window = CommandLine {
            chart: None,
            position: Some((120, 80)),
        };
        assert_eq!(should_forward(&new_window), None);

        let positioned_chart = CommandLine {
            chart: Some(PathBuf::from("song.mgxc")),
            position: Some((120, 80)),
        };
        assert_eq!(should_forward(&positioned_chart), None);
    }

    #[cfg(unix)]
    mod unix_tests {
        use std::fs;
        use std::os::unix::net::UnixListener;
        use std::path::{Path, PathBuf};
        use std::time::Duration;

        use super::super::{Listener, try_forward_open_at};

        fn test_socket_path(name: &str) -> PathBuf {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .ancestors()
                .nth(3)
                .expect("workspace root");
            let directory = root.join("target");
            let _ = fs::create_dir_all(&directory);
            let path = directory.join(format!("ipc-{name}-{}.sock", std::process::id()));
            let _ = fs::remove_file(&path);
            path
        }

        #[test]
        fn forwards_saved_mgxc_to_running_instance_without_spawning_new_window() {
            let sock = test_socket_path("forward");
            let listener = Listener::bind_at(sock.clone()).expect("bind test socket");
            let (rx, mut guard) = listener.start();

            let chart = Path::new("/charts/saved_song.mgxc");
            assert!(try_forward_open_at(&sock, chart));
            let received = rx
                .recv_timeout(Duration::from_secs(2))
                .expect("receive forwarded path");
            assert_eq!(received, chart);

            guard.cleanup();
            assert!(!sock.exists());
        }

        #[test]
        fn does_not_forward_when_no_instance_is_running() {
            let sock = test_socket_path("missing");
            assert!(!try_forward_open_at(
                &sock,
                Path::new("/charts/saved_song.mgxc")
            ));
        }

        #[test]
        fn recovers_from_stale_socket_and_preserves_live_instance() {
            let sock = test_socket_path("stale");
            // Create a stale socket file by binding and dropping without removing the file.
            {
                let _stale = UnixListener::bind(&sock).expect("create stale socket");
            }
            assert!(sock.exists());

            // A new instance should replace the stale socket and receive forwarded charts.
            let listener = Listener::bind_at(sock.clone()).expect("reclaim stale socket");
            let (rx, mut guard) = listener.start();

            // A secondary window (e.g. File > New window) must not steal the live socket.
            assert!(Listener::bind_at(sock.clone()).is_none());

            let chart = Path::new("/charts/another.mgxc");
            assert!(try_forward_open_at(&sock, chart));
            assert_eq!(
                rx.recv_timeout(Duration::from_secs(2))
                    .expect("receive path"),
                chart
            );

            guard.cleanup();
        }
    }
}
