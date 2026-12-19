use anyhow::{Result, anyhow};
use lsp_client::{LspClient, LspMessage};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};

#[derive(Debug, Clone, Default)]
pub struct Diagnostic {
    pub line: u32,
    pub col: u32,
    pub message: String,
    pub severity: String,
}

#[derive(Debug, Clone, Default)]
pub struct CompletionItem {
    pub label: String,
    pub detail: String,
    pub insert_text: String,
}

#[derive(Debug, Clone, Default)]
pub struct LspLocation {
    pub path: PathBuf,
    pub line: u32,
    pub col: u32,
}

#[allow(dead_code)]
pub struct LspServer {
    pub client: LspClient,
    pub language: String,
    pub root: PathBuf,
    pub initialized: bool,
    init_id: i64,
    pending: Vec<(String, Value, bool)>,
    pub next_version: AtomicI64,
    pub open_docs: HashMap<String, i32>,
}

impl LspServer {
    fn send(&mut self, method: &str, params: Value, request: bool) {
        if !self.initialized {
            self.pending.push((method.into(), params, request));
        } else if request {
            let _ = self.client.send_request(method, params);
        } else {
            let _ = self.client.send_notification(method, params);
        }
    }
}

pub struct LspManager {
    servers: HashMap<String, LspServer>,               // key = lang
    pub diagnostics: HashMap<String, Vec<Diagnostic>>, // uri/path -> diagnostics
    pub last_hover: Option<String>,
    pub last_completions: Vec<CompletionItem>,
    pub last_locations: Vec<LspLocation>,
    pub last_actions: Vec<String>,
    pub last_format_edits: Vec<(u32, u32, u32, u32, String)>, // start_line,start_col,end_line,end_col,new_text
    pub status: String,
}

impl LspManager {
    pub fn new() -> Self {
        Self {
            servers: HashMap::new(),
            diagnostics: HashMap::new(),
            last_hover: None,
            last_completions: Vec::new(),
            last_locations: Vec::new(),
            last_actions: Vec::new(),
            last_format_edits: Vec::new(),
            status: "LSP: inactivo".into(),
        }
    }

    pub fn server_command(
        lang: &str,
        config: &crate::config::Config,
    ) -> Option<(String, Vec<String>)> {
        match lang {
            "rust" => Some((config.lsp.rust_analyzer.clone(), vec![])),
            "javascript" | "typescript" | "tsx" => Some((
                config.lsp.typescript_language_server.clone(),
                vec!["--stdio".into()],
            )),
            "python" => Some((config.lsp.pylsp.clone(), vec![])),
            "go" => Some((config.lsp.gopls.clone(), vec![])),
            "c" | "cpp" => Some((config.lsp.clangd.clone(), vec![])),
            "html" => Some((
                config.lsp.html_language_server.clone(),
                vec!["--stdio".into()],
            )),
            "css" => Some((
                config.lsp.css_language_server.clone(),
                vec!["--stdio".into()],
            )),
            "json" => Some((
                config.lsp.json_language_server.clone(),
                vec!["--stdio".into()],
            )),
            "yaml" => Some((
                config.lsp.yaml_language_server.clone(),
                vec!["--stdio".into()],
            )),
            _ => None,
        }
    }

    pub fn ensure_server(
        &mut self,
        lang: &str,
        root: &Path,
        config: &crate::config::Config,
    ) -> Result<()> {
        if self.servers.contains_key(lang) {
            return Ok(());
        }
        let Some((cmd, args)) = Self::server_command(lang, config) else {
            return Err(anyhow!("no LSP configured for {lang}"));
        };
        let client = LspClient::start(&cmd, &args)?;
        let root_uri = path_to_uri(root);
        let init_params = json!({
            "processId": std::process::id(),
            "rootUri": root_uri,
            "rootPath": root.display().to_string(),
            "capabilities": {
                "textDocument": {
                    "hover": {"contentFormat": ["plaintext", "markdown"]},
                    "completion": {"completionItem": {"snippetSupport": false}},
                    "definition": {},
                    "references": {},
                    "rename": {},
                    "formatting": {},
                    "codeAction": {},
                    "publishDiagnostics": {}
                },
                "workspace": {"workspaceFolders": true}
            },
            "workspaceFolders": [{"uri": root_uri, "name": root.file_name().unwrap_or_default().to_string_lossy()}]
        });
        let init_id = client.send_request("initialize", init_params)?;
        self.servers.insert(
            lang.to_string(),
            LspServer {
                client,
                language: lang.to_string(),
                root: root.to_path_buf(),
                initialized: false,
                init_id,
                pending: Vec::new(),
                next_version: AtomicI64::new(1),
                open_docs: HashMap::new(),
            },
        );
        self.status = format!("LSP iniciado: {cmd} ({lang})");
        Ok(())
    }

    pub fn did_open(
        &mut self,
        lang: &str,
        root: &Path,
        path: &Path,
        text: &str,
        config: &crate::config::Config,
    ) {
        if self.ensure_server(lang, root, config).is_err() {
            return;
        }
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let version = 1;
        server.open_docs.insert(uri.clone(), version);
        server.send(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": uri,
                    "languageId": lang,
                    "version": version,
                    "text": text
                }
            }),
            false,
        );
    }

    pub fn did_change(
        &mut self,
        lang: &str,
        root: &Path,
        path: &Path,
        text: &str,
        config: &crate::config::Config,
    ) {
        if self.ensure_server(lang, root, config).is_err() {
            return;
        }
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let version = server.next_version.fetch_add(1, Ordering::Relaxed) as i32 + 1;
        server.open_docs.insert(uri.clone(), version);
        server.send(
            "textDocument/didChange",
            json!({
                "textDocument": {"uri": uri, "version": version},
                "contentChanges": [{"text": text}]
            }),
            false,
        );
    }

    pub fn did_save(&mut self, lang: &str, path: &Path) {
        let Some(server) = self.servers.get(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let _ = server.client.send_notification(
            "textDocument/didSave",
            json!({
                "textDocument": {"uri": uri}
            }),
        );
    }

    pub fn request_completion(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        server.send(
            "textDocument/completion",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col}
            }),
            true,
        );
    }

    pub fn request_hover(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let _ = server.client.send_request(
            "textDocument/hover",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col}
            }),
        );
    }

    pub fn request_definition(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let _ = server.client.send_request(
            "textDocument/definition",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col}
            }),
        );
    }

    pub fn request_references(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let _ = server.client.send_request(
            "textDocument/references",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col},
                "context": {"includeDeclaration": true}
            }),
        );
    }

    pub fn request_rename(&mut self, lang: &str, path: &Path, line: u32, col: u32, new_name: &str) {
        let Some(server) = self.servers.get(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let _ = server.client.send_request(
            "textDocument/rename",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col},
                "newName": new_name
            }),
        );
    }

    pub fn request_formatting(&mut self, lang: &str, path: &Path) {
        let Some(server) = self.servers.get(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let _ = server.client.send_request(
            "textDocument/formatting",
            json!({
                "textDocument": {"uri": uri},
                "options": {"tabSize": 4, "insertSpaces": true}
            }),
        );
    }

    pub fn request_code_action(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let _ = server.client.send_request("textDocument/codeAction", json!({
            "textDocument": {"uri": uri},
            "range": {"start": {"line": line, "character": col}, "end": {"line": line, "character": col}},
            "context": {"diagnostics": []}
        }));
    }

    pub fn poll(&mut self) {
        let langs: Vec<String> = self.servers.keys().cloned().collect();
        let mut pending: Vec<(String, lsp_client::LspEvent)> = Vec::new();
        for lang in langs {
            if let Some(server) = self.servers.get(&lang) {
                while let Ok(ev) = server.client.events.try_recv() {
                    pending.push((lang.clone(), ev));
                }
            }
        }
        for (lang, ev) in pending {
            match ev {
                lsp_client::LspEvent::Message(msg) => {
                    if let Some(server) = self.servers.get_mut(&lang) {
                        if msg.method.is_none()
                            && msg.id.as_ref().and_then(Value::as_i64) == Some(server.init_id)
                            && !server.initialized
                        {
                            if msg.error.is_some() {
                                self.status = format!("Error al iniciar {lang}: {:?}", msg.error);
                                continue;
                            }
                            let _ = server.client.send_notification("initialized", json!({}));
                            server.initialized = true;
                            for (method, params, request) in std::mem::take(&mut server.pending) {
                                server.send(&method, params, request);
                            }
                            continue;
                        }
                        if let Some(id) = msg.id.clone().filter(|_| msg.method.is_some()) {
                            let result = if msg.method.as_deref() == Some("workspace/configuration")
                            {
                                let count = msg
                                    .params
                                    .as_ref()
                                    .and_then(|p| p.get("items"))
                                    .and_then(Value::as_array)
                                    .map_or(0, Vec::len);
                                json!(vec![Value::Null; count])
                            } else {
                                Value::Null
                            };
                            let _ = server.client.send_response(id, result);
                            continue;
                        }
                    }
                    self.handle_message(msg);
                }
                lsp_client::LspEvent::Stderr(line) => {
                    log::debug!("LSP {lang} stderr: {line}");
                }
                lsp_client::LspEvent::Exited => {
                    self.status = format!("LSP salió: {lang}");
                }
            }
        }
    }

    fn handle_message(&mut self, msg: LspMessage) {
        // notifications
        if let Some(method) = msg.method.as_deref() {
            if method == "textDocument/publishDiagnostics" {
                if let Some(params) = msg.params {
                    let uri = params
                        .get("uri")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let mut diags = Vec::new();
                    if let Some(arr) = params.get("diagnostics").and_then(|v| v.as_array()) {
                        for d in arr {
                            let line = d
                                .pointer("/range/start/line")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0) as u32;
                            let col = d
                                .pointer("/range/start/character")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0) as u32;
                            let message = d
                                .get("message")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let severity =
                                match d.get("severity").and_then(|v| v.as_u64()).unwrap_or(1) {
                                    1 => "error",
                                    2 => "warning",
                                    3 => "info",
                                    _ => "hint",
                                }
                                .to_string();
                            diags.push(Diagnostic {
                                line,
                                col,
                                message,
                                severity,
                            });
                        }
                    }
                    self.diagnostics.insert(uri, diags);
                }
                return;
            }
            // other notifications ignored
            return;
        }

        // responses
        if let Some(result) = msg.result {
            self.handle_result(result);
        }
    }

    fn handle_result(&mut self, result: Value) {
        // hover
        if let Some(contents) = result.get("contents") {
            let text = extract_hover_text(contents);
            if !text.is_empty() {
                self.last_hover = Some(text);
                return;
            }
        }
        // completion list
        if let Some(items) = result.get("items").and_then(|v| v.as_array()) {
            self.last_completions = items
                .iter()
                .take(50)
                .filter_map(|it| {
                    let label = it.get("label").and_then(|v| v.as_str())?.to_string();
                    let detail = it
                        .get("detail")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let insert_text = it
                        .get("insertText")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&label)
                        .to_string();
                    Some(CompletionItem {
                        label,
                        detail,
                        insert_text,
                    })
                })
                .collect();
            return;
        }
        // completion array
        if let Some(arr) = result.as_array() {
            // could be locations or completions or actions
            if arr.first().and_then(|v| v.get("label")).is_some() {
                self.last_completions = arr
                    .iter()
                    .take(50)
                    .filter_map(|it| {
                        let label = it.get("label").and_then(|v| v.as_str())?.to_string();
                        let detail = it
                            .get("detail")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let insert_text = it
                            .get("insertText")
                            .and_then(|v| v.as_str())
                            .unwrap_or(&label)
                            .to_string();
                        Some(CompletionItem {
                            label,
                            detail,
                            insert_text,
                        })
                    })
                    .collect();
                return;
            }
            if arr
                .first()
                .and_then(|v| v.get("uri").or_else(|| v.get("targetUri")))
                .is_some()
            {
                self.last_locations = arr.iter().filter_map(parse_location).collect();
                return;
            }
            if arr.first().and_then(|v| v.get("title")).is_some() {
                self.last_actions = arr
                    .iter()
                    .filter_map(|v| {
                        v.get("title")
                            .and_then(|s| s.as_str())
                            .map(|s| s.to_string())
                    })
                    .collect();
                return;
            }
        }
        // single location
        if result.get("uri").is_some() || result.get("targetUri").is_some() {
            if let Some(loc) = parse_location(&result) {
                self.last_locations = vec![loc];
            }
            return;
        }
        // formatting edits
        if let Some(arr) = result.as_array()
            && arr.first().and_then(|v| v.get("newText")).is_some()
        {
            self.last_format_edits = arr
                .iter()
                .filter_map(|e| {
                    let sl = e.pointer("/range/start/line")?.as_u64()? as u32;
                    let sc = e.pointer("/range/start/character")?.as_u64()? as u32;
                    let el = e.pointer("/range/end/line")?.as_u64()? as u32;
                    let ec = e.pointer("/range/end/character")?.as_u64()? as u32;
                    let nt = e.get("newText")?.as_str()?.to_string();
                    Some((sl, sc, el, ec, nt))
                })
                .collect();
            return;
        }
        // workspaceEdit (rename)
        if let Some(changes) = result.get("changes").and_then(|v| v.as_object()) {
            // store as actions summary
            let mut count = 0usize;
            for (_uri, edits) in changes {
                if let Some(arr) = edits.as_array() {
                    count += arr.len();
                }
            }
            self.last_actions = vec![format!("Rename aplicado: {count} ediciones (ver archivo)")];
            // apply edits is complex; keep as status
            self.status = format!("Rename: {count} ediciones recibidas");
        }
    }

    pub fn all_diagnostics(&self) -> Vec<(String, Diagnostic)> {
        let mut out = Vec::new();
        for (uri, diags) in &self.diagnostics {
            for d in diags {
                out.push((uri.clone(), d.clone()));
            }
        }
        out
    }
}

fn extract_hover_text(contents: &Value) -> String {
    if let Some(s) = contents.as_str() {
        return s.to_string();
    }
    if let Some(s) = contents.get("value").and_then(|v| v.as_str()) {
        return s.to_string();
    }
    if let Some(arr) = contents.as_array() {
        return arr
            .iter()
            .filter_map(|v| {
                if let Some(s) = v.as_str() {
                    Some(s.to_string())
                } else {
                    v.get("value")
                        .and_then(|x| x.as_str())
                        .map(|s| s.to_string())
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
    }
    String::new()
}

fn parse_location(v: &Value) -> Option<LspLocation> {
    let uri = v.get("uri").or_else(|| v.get("targetUri"))?.as_str()?;
    let line = v
        .pointer("/range/start/line")
        .or_else(|| v.pointer("/targetSelectionRange/start/line"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let col = v
        .pointer("/range/start/character")
        .or_else(|| v.pointer("/targetSelectionRange/start/character"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    Some(LspLocation {
        path: uri_to_path(uri),
        line,
        col,
    })
}

pub fn path_to_uri(path: &Path) -> String {
    let p = path.display().to_string().replace('\\', "/");
    if p.starts_with('/') {
        format!("file://{p}")
    } else {
        format!("file:///{p}")
    }
}

pub fn uri_to_path(uri: &str) -> PathBuf {
    let s = uri.strip_prefix("file://").unwrap_or(uri);
    let s = if cfg!(windows) {
        s.trim_start_matches('/')
    } else {
        s
    };
    PathBuf::from(s.replace("%20", " "))
}
