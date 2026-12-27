use std::fmt;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use async_channel::Sender;
use serde::{Deserialize, Serialize};

const REPLY_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum IpcCommand {
    Status,
    Show,
    Quit,
    ToggleMute,
    VolumeUp,
    VolumeDown,
    OutputList,
    OutputSet { device_id: String },
    ProfileSet { profile: String },
    ProfileNext,
    DspSet { enabled: bool },
    EqSet { band: usize, gain_db: f32 },
    EffectsBass { gain_db: f32 },
    EffectsClarity { gain_db: f32 },
    History,
    ResetDevices,
    ResetAll,
}

impl IpcCommand {
    pub fn parse(line: &str) -> Result<Self, String> {
        let parts = line.split_whitespace().collect::<Vec<_>>();
        let Some((&first, rest)) = parts.split_first() else {
            return Err("empty command".to_string());
        };
        match (first, rest) {
            ("status", []) => Ok(Self::Status),
            ("show", []) => Ok(Self::Show),
            ("quit", []) => Ok(Self::Quit),
            ("mute", []) | ("toggle-mute", []) => Ok(Self::ToggleMute),
            ("volume", ["up"]) => Ok(Self::VolumeUp),
            ("volume", ["down"]) => Ok(Self::VolumeDown),
            ("output", ["list"]) => Ok(Self::OutputList),
            ("output", ["set", device_id]) => Ok(Self::OutputSet {
                device_id: (*device_id).to_string(),
            }),
            ("profile", ["next"]) => Ok(Self::ProfileNext),
            ("profile", ["set", profile]) => Ok(Self::ProfileSet {
                profile: (*profile).to_string(),
            }),
            ("dsp", ["on"]) => Ok(Self::DspSet { enabled: true }),
            ("dsp", ["off"]) => Ok(Self::DspSet { enabled: false }),
            ("eq", [band, gain]) => {
                let band = band
                    .parse::<usize>()
                    .map_err(|_| format!("invalid equalizer band: {band}"))?;
                let gain_db = gain
                    .parse::<f32>()
                    .map_err(|_| format!("invalid gain: {gain}"))?;
                Ok(Self::EqSet { band, gain_db })
            }
            ("effects", ["bass", gain]) => {
                let gain_db = gain
                    .parse::<f32>()
                    .map_err(|_| format!("invalid gain: {gain}"))?;
                Ok(Self::EffectsBass { gain_db })
            }
            ("effects", ["clarity", gain]) => {
                let gain_db = gain
                    .parse::<f32>()
                    .map_err(|_| format!("invalid gain: {gain}"))?;
                Ok(Self::EffectsClarity { gain_db })
            }
            ("history", []) => Ok(Self::History),
            ("reset", ["devices"]) => Ok(Self::ResetDevices),
            ("reset", ["all"]) | ("reset", []) => Ok(Self::ResetAll),
            _ => Err(format!("unknown command: {line}")),
        }
    }
}

pub struct IpcRequest {
    pub command: IpcCommand,
    pub reply: mpsc::SyncSender<String>,
}

pub struct IpcServer {
    socket_path: PathBuf,
    stop: Arc<AtomicBool>,
    listener_thread: Option<JoinHandle<()>>,
    requests: async_channel::Receiver<IpcRequest>,
}

impl IpcServer {
    pub fn start(socket_path: Option<PathBuf>) -> Result<Self, IpcError> {
        let socket_path = socket_path.unwrap_or_else(ipc_socket_path);
        if let Some(parent) = socket_path.parent() {
            fs::create_dir_all(parent).map_err(IpcError::Io)?;
        }
        let _ = fs::remove_file(&socket_path);
        let listener = UnixListener::bind(&socket_path).map_err(IpcError::Io)?;
        listener.set_nonblocking(true).map_err(IpcError::Io)?;

        let (request_tx, requests) = async_channel::unbounded();
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let listener_thread = thread::Builder::new()
            .name("swara-ipc".to_string())
            .spawn(move || listen_loop(listener, request_tx, thread_stop))
            .map_err(IpcError::Io)?;

        Ok(Self {
            socket_path,
            stop,
            listener_thread: Some(listener_thread),
            requests,
        })
    }

    pub fn socket_path(&self) -> &std::path::Path {
        &self.socket_path
    }

    pub fn subscribe(&self) -> async_channel::Receiver<IpcRequest> {
        self.requests.clone()
    }
}

impl Drop for IpcServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.listener_thread.take() {
            let _ = handle.join();
        }
        let _ = fs::remove_file(&self.socket_path);
    }
}

fn listen_loop(listener: UnixListener, requests: Sender<IpcRequest>, stop: Arc<AtomicBool>) {
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let requests = requests.clone();
                thread::spawn(move || handle_client(stream, requests));
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break,
        }
    }
}

fn handle_client(stream: UnixStream, requests: Sender<IpcRequest>) {
    let Ok(mut writer) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let reply = match IpcCommand::parse(trimmed) {
            Ok(command) => {
                let (reply_tx, reply_rx) = mpsc::sync_channel(1);
                if requests
                    .send_blocking(IpcRequest {
                        command,
                        reply: reply_tx,
                    })
                    .is_err()
                {
                    "error: Swara is shutting down".to_string()
                } else {
                    match reply_rx.recv_timeout(REPLY_TIMEOUT) {
                        Ok(reply) => reply,
                        Err(RecvTimeoutError::Timeout) => {
                            "error: Swara did not respond in time".to_string()
                        }
                        Err(RecvTimeoutError::Disconnected) => {
                            "error: Swara closed the request".to_string()
                        }
                    }
                }
            }
            Err(error) => format!("error: {error}"),
        };
        let _ = writeln!(writer, "{reply}");
        let _ = writer.flush();
        break;
    }
}

pub fn ipc_socket_path() -> PathBuf {
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR")
        && !runtime.is_empty()
    {
        return PathBuf::from(runtime).join("swara").join("ipc.sock");
    }
    std::env::temp_dir().join("swara-ipc.sock")
}

pub fn send_command(line: &str) -> Result<String, IpcError> {
    send_command_to(&ipc_socket_path(), line)
}

fn send_command_to(path: &std::path::Path, line: &str) -> Result<String, IpcError> {
    let mut stream = UnixStream::connect(path).map_err(|error| {
        IpcError::Io(io::Error::new(
            error.kind(),
            format!(
                "cannot connect to Swara at {} ({error}). Is Swara running?",
                path.display()
            ),
        ))
    })?;
    stream
        .set_read_timeout(Some(REPLY_TIMEOUT))
        .map_err(IpcError::Io)?;
    stream
        .set_write_timeout(Some(REPLY_TIMEOUT))
        .map_err(IpcError::Io)?;
    writeln!(stream, "{line}").map_err(IpcError::Io)?;
    stream.flush().map_err(IpcError::Io)?;
    let mut reader = BufReader::new(stream);
    let mut response = String::new();
    reader.read_to_string(&mut response).map_err(IpcError::Io)?;
    if response.is_empty() {
        return Err(IpcError::Io(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Swara closed the connection without a reply",
        )));
    }
    Ok(response.trim_end().to_string())
}

#[derive(Debug)]
pub enum IpcError {
    Io(io::Error),
}

impl fmt::Display for IpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for IpcError {}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::net::UnixListener;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{IpcCommand, send_command_to};

    #[test]
    fn parses_cli_commands() {
        assert_eq!(IpcCommand::parse("status"), Ok(IpcCommand::Status));
        assert_eq!(IpcCommand::parse("mute"), Ok(IpcCommand::ToggleMute));
        assert_eq!(IpcCommand::parse("volume up"), Ok(IpcCommand::VolumeUp));
        assert_eq!(
            IpcCommand::parse("output set output-headphones"),
            Ok(IpcCommand::OutputSet {
                device_id: "output-headphones".into()
            })
        );
        assert_eq!(
            IpcCommand::parse("profile set music"),
            Ok(IpcCommand::ProfileSet {
                profile: "music".into()
            })
        );
        assert_eq!(
            IpcCommand::parse("eq 3 -2.5"),
            Ok(IpcCommand::EqSet {
                band: 3,
                gain_db: -2.5
            })
        );
        assert_eq!(
            IpcCommand::parse("effects bass 4"),
            Ok(IpcCommand::EffectsBass { gain_db: 4.0 })
        );
        assert_eq!(
            IpcCommand::parse("reset devices"),
            Ok(IpcCommand::ResetDevices)
        );
        assert_eq!(IpcCommand::parse("reset all"), Ok(IpcCommand::ResetAll));
        assert_eq!(IpcCommand::parse("reset"), Ok(IpcCommand::ResetAll));
        assert!(IpcCommand::parse("reset unknown").is_err());
        assert!(IpcCommand::parse("").is_err());
        assert!(IpcCommand::parse("unknown").is_err());
        assert!(IpcCommand::parse("eq x 4").is_err());
    }

    #[test]
    fn reads_multiline_reply_until_server_closes() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "swara-ipc-test-{}-{unique}.sock",
            std::process::id()
        ));
        let listener = UnixListener::bind(&path).unwrap();
        let server_path = path.clone();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
            let mut request = String::new();
            std::io::BufRead::read_line(&mut reader, &mut request).unwrap();
            assert_eq!(request.trim(), "history");
            let mut stream = stream;
            stream.write_all(b"Devices:\n  Speakers\n").unwrap();
            drop(stream);
            let _ = std::fs::remove_file(server_path);
        });

        let reply = send_command_to(&path, "history").unwrap();

        server.join().unwrap();
        assert_eq!(reply, "Devices:\n  Speakers");
    }
}
