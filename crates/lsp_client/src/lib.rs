use anyhow::{Context, Result, anyhow};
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

fn read_message<R: Read + BufRead>(reader: &mut R) -> Result<Option<Vec<LspMessage>>> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let line_trim = line.trim_end_matches(['\r', '\n']);
        if line_trim.is_empty() {
            break;
        }
        if let Some((name, value)) = line_trim.split_once(':')
            && name.trim().eq_ignore_ascii_case("Content-Length")
        {
            content_length = Some(value.trim().parse()?);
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
}
