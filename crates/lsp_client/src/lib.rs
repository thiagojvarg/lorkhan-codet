use anyhow::{Context, Result, anyhow, bail};
use crossbeam_channel::{Receiver, Sender, unbounded};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LspMessage {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
}

#[derive(Debug, Clone)]
pub enum LspEvent {
    Message(LspMessage),
    Stderr(String),
    Exited,
}

pub struct LspClient {
    child: Child,
    stdin: Arc<Mutex<ChildStdin>>,
    next_id: AtomicI64,
    pub events: Receiver<LspEvent>,
}

impl LspClient {
    pub fn start(program: &str, args: &[String]) -> Result<Self> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("failed to spawn LSP server: {program}"))?;
        let stdin = child.stdin.take().ok_or_else(|| anyhow!("no stdin"))?;
        let stdout = child.stdout.take().ok_or_else(|| anyhow!("no stdout"))?;
        let stderr = child.stderr.take().ok_or_else(|| anyhow!("no stderr"))?;
        let (tx, rx) = unbounded();
        spawn_reader(stdout, tx.clone());
        spawn_stderr(stderr, tx.clone());
        Ok(Self {
            child,
            stdin: Arc::new(Mutex::new(stdin)),
            next_id: AtomicI64::new(1),
            events: rx,
        })
    }

    pub fn send_request(&self, method: &str, params: Value) -> Result<i64> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });
        self.send_raw(&msg)?;
        Ok(id)
    }

    pub fn send_notification(&self, method: &str, params: Value) -> Result<()> {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params
        });
        self.send_raw(&msg)
    }

    pub fn send_response(&self, id: Value, result: Value) -> Result<()> {
        let msg = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": result
        });
        self.send_raw(&msg)
    }

    fn send_raw(&self, value: &Value) -> Result<()> {
        let body = serde_json::to_vec(value)?;
        let mut stdin = self
            .stdin
            .lock()
            .map_err(|_| anyhow!("stdin lock poisoned"))?;
        write!(stdin, "Content-Length: {}\r\n\r\n", body.len())?;
        stdin.write_all(&body)?;
        stdin.flush()?;
        Ok(())
    }

    pub fn shutdown(&mut self) {
        let _ = self.send_request("shutdown", Value::Null);
        let _ = self.send_notification("exit", Value::Null);
        let deadline = Instant::now() + Duration::from_millis(400);
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                _ => break,
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for LspClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        // Reap the child to avoid leaving zombie processes behind.
        let _ = self.child.wait();
    }
}

fn spawn_reader(stdout: std::process::ChildStdout, tx: Sender<LspEvent>) {
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            match read_message(&mut reader) {
                Ok(Some(msgs)) => {
                    for msg in msgs {
                        if tx.send(LspEvent::Message(msg)).is_err() {
                            return;
                        }
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    log::warn!("LSP reader error: {error}");
                    break;
                }
            }
        }
        let _ = tx.send(LspEvent::Exited);
    });
}

fn spawn_stderr(stderr: std::process::ChildStderr, tx: Sender<LspEvent>) {
    thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line in reader.lines().map_while(|line| line.ok()) {
            if tx.send(LspEvent::Stderr(line)).is_err() {
                break;
            }
        }
    });
}

const MAX_HEADER_LINE_BYTES: usize = 8 * 1024;
const MAX_CONTENT_LENGTH: usize = 64 * 1024 * 1024;

fn read_header_line<R: BufRead>(reader: &mut R) -> Result<Option<String>> {
    let mut line = Vec::new();
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if line.is_empty() {
                return Ok(None);
            }
            break;
        }
        let (chunk_len, found_newline) = match available.iter().position(|&b| b == b'\n') {
            Some(pos) => (pos + 1, true),
            None => (available.len(), false),
        };
        if line.len() + chunk_len > MAX_HEADER_LINE_BYTES {
            bail!("LSP header line exceeds {MAX_HEADER_LINE_BYTES} bytes");
        }
        line.extend_from_slice(&available[..chunk_len]);
        reader.consume(chunk_len);
        if found_newline {
            break;
        }
    }
    Ok(Some(String::from_utf8_lossy(&line).into_owned()))
}

fn read_message<R: Read + BufRead>(reader: &mut R) -> Result<Option<Vec<LspMessage>>> {
    let mut content_length: Option<usize> = None;
    loop {
        let Some(line) = read_header_line(reader)? else {
            return Ok(None);
        };
        let line_trim = line.trim_end_matches(['\r', '\n']);
        if line_trim.is_empty() {
            break;
        }
        if let Some((name, value)) = line_trim.split_once(':')
            && name.trim().eq_ignore_ascii_case("Content-Length")
        {
            let len: usize = value
                .trim()
                .parse()
                .map_err(|_| anyhow!("invalid Content-Length"))?;
            if len > MAX_CONTENT_LENGTH {
                bail!("LSP Content-Length {len} exceeds {MAX_CONTENT_LENGTH} bytes");
            }
            content_length = Some(len);
        }
    }
    let len = content_length.ok_or_else(|| anyhow!("missing Content-Length"))?;
    let mut body = vec![0u8; len];
    reader.read_exact(&mut body)?;
    let value: Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(error) => {
            log::warn!("LSP invalid JSON message ignored: {error}");
            return Ok(Some(Vec::new()));
        }
    };
    let mut messages = Vec::new();
    let values: Vec<Value> = match value {
        Value::Array(items) => items,
        other => vec![other],
    };
    for item in values {
        match serde_json::from_value::<LspMessage>(item) {
            Ok(msg) => messages.push(msg),
            Err(error) => log::warn!("LSP message could not be decoded: {error}"),
        }
    }
    Ok(Some(messages))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn framed(body: &str) -> Vec<u8> {
        format!("Content-Length: {}\r\n\r\n{}", body.len(), body).into_bytes()
    }

    #[test]
    fn reads_frames_and_skips_invalid_json() {
        let mut input = framed("{not json");
        input.extend(framed(r#"{"jsonrpc":"2.0","id":1,"result":{"ok":true}}"#));
        input.extend(framed(
            r#"[{"jsonrpc":"2.0","method":"a"},{"jsonrpc":"2.0","method":"b"}]"#,
        ));
        let mut cursor = Cursor::new(input);
        let first = read_message(&mut cursor).unwrap().unwrap();
        assert!(first.is_empty());
        let second = read_message(&mut cursor).unwrap().unwrap();
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].id, Some(Value::from(1)));
        let third = read_message(&mut cursor).unwrap().unwrap();
        assert_eq!(third.len(), 2);
        assert!(read_message(&mut cursor).unwrap().is_none());
    }

    #[test]
    fn rejects_oversized_frames_and_header_lines() {
        let mut huge = Cursor::new(format!(
            "Content-Length: {}\r\n\r\n",
            MAX_CONTENT_LENGTH + 1
        ));
        assert!(read_message(&mut huge).is_err());

        let mut long_header = Cursor::new(format!(
            "X-Big: {}\r\n\r\n",
            "a".repeat(MAX_HEADER_LINE_BYTES)
        ));
        assert!(read_message(&mut long_header).is_err());

        let mut invalid = Cursor::new("Content-Length: nope\r\n\r\n");
        assert!(read_message(&mut invalid).is_err());
    }
}
