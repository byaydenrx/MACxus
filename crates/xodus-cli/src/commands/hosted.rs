//! What a macOS launcher would otherwise have to run beside a game: the
//! account service, the loopback bridge the Windows runtime talks to, and the
//! wait for a game that was started by its own launcher. `run` owns all three,
//! so a game keeps working after the launcher that started it quits.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UnixStream};
use tokio::process::{Child, Command};
use tokio::task::JoinHandle;

const KEY_LENGTH: usize = 64;
const READY_TIMEOUT: Duration = Duration::from_secs(90);

pub struct AccountService {
    child: Child,
    bridge: JoinHandle<()>,
    port: u16,
    key: String,
    directory: TempDir,
}

impl AccountService {
    /// Starts the service that lives beside this executable.
    pub async fn start() -> Result<Self, String> {
        let own = std::env::current_exe().map_err(|e| format!("could not find the backend: {e}"))?;
        Self::start_with(&own.with_file_name("xodus-service"), READY_TIMEOUT).await
    }

    async fn start_with(program: &Path, timeout: Duration) -> Result<Self, String> {
        // tempfile makes the directory 0700, and the short name keeps the
        // socket inside macOS's 104 byte limit.
        let directory = tempfile::Builder::new().prefix("xs-").tempdir()
            .map_err(|e| format!("could not make the service folder: {e}"))?;
        let socket = directory.path().join("xodus.sock");
        // stdin closes when this process dies, which ends the service too.
        let mut child = Command::new(program)
            .env("XDG_RUNTIME_DIR", directory.path())
            .env("XODUS_EXIT_WITH_PARENT", "1")
            .env("XODUS_LOG", "error")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("could not start the account service: {e}"))?;
        let deadline = tokio::time::Instant::now() + timeout;
        while UnixStream::connect(&socket).await.is_err() {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(format!("the account service stopped ({status})"));
            }
            if tokio::time::Instant::now() >= deadline {
                return Err("the account service did not become ready".into());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let listener = TcpListener::bind(("127.0.0.1", 0)).await
            .map_err(|e| format!("could not open the bridge: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let key = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
        let bridge = tokio::spawn(accept(listener, socket, key.clone()));
        Ok(Self { child, bridge, port, key, directory })
    }

    pub fn configure(&self, command: &mut Command) {
        command
            .env("XODUS_SOCKET", self.directory.path().join("xodus.sock"))
            .env("XODUS_BRIDGE_PORT", self.port.to_string())
            .env("XODUS_BRIDGE_KEY", &self.key)
            .env("XODUS_SAVE_SYNC", "auto");
    }

    pub async fn stop(mut self) {
        self.bridge.abort();
        drop(self.child.stdin.take());
        if tokio::time::timeout(Duration::from_secs(4), self.child.wait()).await.is_err() {
            let _ = self.child.kill().await;
        }
    }
}

async fn accept(listener: TcpListener, socket: PathBuf, key: String) {
    let mut clients = tokio::task::JoinSet::new();
    loop {
        tokio::select! {
            Ok((client, _)) = listener.accept() => {
                let (socket, key) = (socket.clone(), key.clone());
                clients.spawn(async move { let _ = relay(client, &socket, key.as_bytes()).await; });
            }
            Some(_) = clients.join_next(), if !clients.is_empty() => {}
        }
    }
}

/// The game proves it was started by us with the key, then speaks to the service.
async fn relay(mut client: TcpStream, socket: &Path, key: &[u8]) -> std::io::Result<()> {
    let mut supplied = [0; KEY_LENGTH];
    tokio::time::timeout(Duration::from_secs(10), client.read_exact(&mut supplied)).await??;
    let difference = supplied.iter().zip(key).fold(0, |all, (a, b)| all | (a ^ b));
    if key.len() != KEY_LENGTH || difference != 0 {
        return client.shutdown().await;
    }
    let mut service = UnixStream::connect(socket).await?;
    tokio::io::copy_bidirectional(&mut client, &mut service).await?;
    Ok(())
}

/// Some games start through a small launcher that quits at once. Waits until
/// nothing runs in the prefix; a stop ends what is left.
pub async fn wait_for_prefix(server: &Path, stopped: impl Fn() -> bool) {
    let Ok(mut waiting) = Command::new(server).arg("-w").kill_on_drop(true).spawn() else { return };
    loop {
        if stopped() {
            let _ = Command::new(server).arg("-k").status().await;
            return;
        }
        if tokio::time::timeout(Duration::from_millis(300), waiting.wait()).await.is_ok() { return }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    async fn echo_service() -> (TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("s");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let mut text = vec![];
                    stream.read_to_end(&mut text).await.unwrap();
                    text.reverse();
                    stream.write_all(&text).await.unwrap();
                });
            }
        });
        (folder, path)
    }

    async fn ask(port: u16, key: &str) -> Vec<u8> {
        let mut client = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        client.write_all(key.as_bytes()).await.unwrap();
        let _ = client.write_all(b"abc").await;
        let _ = client.shutdown().await;
        let mut answer = vec![];
        let _ = client.read_to_end(&mut answer).await;
        answer
    }

    #[tokio::test]
    async fn the_bridge_needs_the_key_and_relays_both_ways() {
        let (_folder, socket) = echo_service().await;
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let key = "a".repeat(KEY_LENGTH);
        let bridge = tokio::spawn(accept(listener, socket, key.clone()));
        assert_eq!(ask(port, &key).await, b"cba");
        assert!(ask(port, &"b".repeat(KEY_LENGTH)).await.is_empty());
        assert_eq!(ask(port, &key).await, b"cba");
        bridge.abort();
    }

    fn script(folder: &Path, name: &str, text: &str) -> PathBuf {
        let path = folder.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{text}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        path
    }

    #[tokio::test]
    async fn a_service_that_quits_is_reported_at_once() {
        let folder = tempfile::tempdir().unwrap();
        let program = script(folder.path(), "service", "exit 3");
        let error = AccountService::start_with(&program, Duration::from_secs(20)).await.err().unwrap();
        assert!(error.contains("stopped"), "{error}");
    }

    #[tokio::test]
    async fn a_stop_ends_what_still_runs_in_the_prefix() {
        let folder = tempfile::tempdir().unwrap();
        let killed = folder.path().join("killed");
        let server = script(folder.path(), "server",
            &format!("if [ \"$1\" = -k ]; then touch '{}'; else exec sleep 30; fi", killed.display()));
        wait_for_prefix(&server, || true).await;
        assert!(killed.exists());
        let quick = script(folder.path(), "quick", "exit 0");
        tokio::time::timeout(Duration::from_secs(10), wait_for_prefix(&quick, || false)).await.unwrap();
    }
}
