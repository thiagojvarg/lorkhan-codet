use anyhow::{Result, anyhow};
use lsp_client::{LspClient, LspMessage};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LspLocation {
    pub path: PathBuf,
    pub line: u32,
    pub col: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEdit {
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
    pub new_text: String,
}

#[derive(Debug, Clone)]
pub struct PendingEdits {
    pub uri: String,
    pub edits: Vec<TextEdit>,
    pub label: String,
}

#[derive(Debug, Clone)]
enum RequestKind {
    Completion { uri: String },
    Hover,
    Definition,
    References,
    Rename { uri: String, version: i32 },
    Formatting { uri: String, version: i32 },
    CodeAction,
}

impl RequestKind {
    fn is_stale(&self, server: &LspServer) -> bool {
        match self {
            RequestKind::Rename { uri, version } | RequestKind::Formatting { uri, version } => {
                server.open_docs.get(uri) != Some(version)
            }
            _ => false,
        }
    }
}

struct PendingCall {
    method: String,
    params: Value,
    kind: Option<RequestKind>,
}

pub struct LspServer {
    client: LspClient,
    root: PathBuf,
    initialized: bool,
    init_id: i64,
    pending: Vec<PendingCall>,
    requests: HashMap<i64, RequestKind>,
    open_docs: HashMap<String, i32>,
}

impl LspServer {
    fn send(&mut self, method: &str, params: Value, kind: Option<RequestKind>) {
        if !self.initialized {
            self.pending.push(PendingCall {
                method: method.to_string(),
                params,
                kind,
            });
            return;
        }
        match kind {
            Some(kind) => match self.client.send_request(method, params) {
                Ok(id) => {
                    self.requests.insert(id, kind);
                }
                Err(error) => log::warn!("LSP request {method} failed: {error}"),
            },
            None => {
                if let Err(error) = self.client.send_notification(method, params) {
                    log::warn!("LSP notification {method} failed: {error}");
                }
            }
        }
    }

    fn document_version(&self, uri: &str) -> i32 {
        self.open_docs.get(uri).copied().unwrap_or(0)
    }
}

pub struct LspManager {
    servers: HashMap<String, LspServer>,               // key = lang
    pub diagnostics: HashMap<String, Vec<Diagnostic>>, // uri -> diagnostics
    pub last_hover: Option<String>,
    pub last_completions: Vec<CompletionItem>,
    pub completions_uri: Option<String>,
    pub last_definition: Option<LspLocation>,
    pub last_locations: Vec<LspLocation>,
    pub last_actions: Vec<String>,
    pub last_format_edits: Vec<PendingEdits>,
    pub status: String,
}

impl LspManager {
    pub fn new() -> Self {
        Self {
            servers: HashMap::new(),
            diagnostics: HashMap::new(),
            last_hover: None,
            last_completions: Vec::new(),
            completions_uri: None,
            last_definition: None,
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
        if let Some(server) = self.servers.get(lang) {
            if server.root == root {
                return Ok(());
            }
            if let Some(mut old) = self.servers.remove(lang) {
                old.client.shutdown();
            }
        }
        let Some((cmd, base_args)) = Self::server_command(lang, config) else {
            return Err(anyhow!("no LSP configured for {lang}"));
        };
        let (program, mut args) = split_command(&cmd);
        let Some(resolved) = resolve_program(&program) else {
            let hint = install_hint(lang);
            self.status = format!(
                "LSP no disponible para {}: no se encontró '{program}' en PATH. {hint}",
                language_label(lang)
            );
            return Err(anyhow!("no se encontró '{program}' en PATH. {hint}"));
        };
        args.extend(base_args);
        let client = match LspClient::start(&resolved.to_string_lossy(), &args) {
            Ok(client) => client,
            Err(error) => {
                self.status = format!(
                    "No se pudo iniciar LSP para {}: {error}",
                    language_label(lang)
                );
                return Err(error);
            }
        };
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
                root: root.to_path_buf(),
                initialized: false,
                init_id,
                pending: Vec::new(),
                requests: HashMap::new(),
                open_docs: HashMap::new(),
            },
        );
        self.status = format!("LSP iniciado: {program} ({})", language_label(lang));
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
        if let Some(previous) = server.open_docs.get(&uri).copied() {
            let version = previous + 1;
            server.open_docs.insert(uri.clone(), version);
            server.send(
                "textDocument/didChange",
                json!({
                    "textDocument": {"uri": uri, "version": version},
                    "contentChanges": [{"text": text}]
                }),
                None,
            );
            return;
        }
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
            None,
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
        if let Some(previous) = server.open_docs.get(&uri).copied() {
            let version = previous + 1;
            server.open_docs.insert(uri.clone(), version);
            server.send(
                "textDocument/didChange",
                json!({
                    "textDocument": {"uri": uri, "version": version},
                    "contentChanges": [{"text": text}]
                }),
                None,
            );
        } else {
            // Never send didChange for a document the server has not opened.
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
                None,
            );
        }
    }

    pub fn did_close(&mut self, lang: &str, path: &Path) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        if server.open_docs.remove(&uri).is_some() {
            server.send(
                "textDocument/didClose",
                json!({"textDocument": {"uri": uri}}),
                None,
            );
        }
    }

    pub fn did_save(&mut self, lang: &str, path: &Path) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        server.send(
            "textDocument/didSave",
            json!({"textDocument": {"uri": uri}}),
            None,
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
            Some(RequestKind::Completion { uri }),
        );
    }

    pub fn request_hover(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        server.send(
            "textDocument/hover",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col}
            }),
            Some(RequestKind::Hover),
        );
    }

    pub fn request_definition(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        server.send(
            "textDocument/definition",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col}
            }),
            Some(RequestKind::Definition),
        );
    }

    pub fn request_references(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        server.send(
            "textDocument/references",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col},
                "context": {"includeDeclaration": true}
            }),
            Some(RequestKind::References),
        );
    }

    pub fn request_rename(&mut self, lang: &str, path: &Path, line: u32, col: u32, new_name: &str) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let version = server.document_version(&uri);
        server.send(
            "textDocument/rename",
            json!({
                "textDocument": {"uri": uri},
                "position": {"line": line, "character": col},
                "newName": new_name
            }),
            Some(RequestKind::Rename { uri, version }),
        );
    }

    pub fn request_formatting(&mut self, lang: &str, path: &Path) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        let version = server.document_version(&uri);
        server.send(
            "textDocument/formatting",
            json!({
                "textDocument": {"uri": uri},
                "options": {"tabSize": 4, "insertSpaces": true}
            }),
            Some(RequestKind::Formatting { uri, version }),
        );
    }

    pub fn request_code_action(&mut self, lang: &str, path: &Path, line: u32, col: u32) {
        let Some(server) = self.servers.get_mut(lang) else {
            return;
        };
        let uri = path_to_uri(path);
        server.send(
            "textDocument/codeAction",
            json!({
                "textDocument": {"uri": uri},
                "range": {"start": {"line": line, "character": col}, "end": {"line": line, "character": col}},
                "context": {"diagnostics": []}
            }),
            Some(RequestKind::CodeAction),
        );
    }

    pub fn reset(&mut self) {
        let servers = std::mem::take(&mut self.servers);
        for (_, mut server) in servers {
            server.client.shutdown();
        }
        self.diagnostics.clear();
        self.last_hover = None;
        self.last_completions.clear();
        self.completions_uri = None;
        self.last_definition = None;
        self.last_locations.clear();
        self.last_actions.clear();
        self.last_format_edits.clear();
        self.status = "LSP: inactivo".into();
    }

    fn handle_exited(&mut self, lang: &str) {
        if let Some(mut server) = self.servers.remove(lang) {
            // The reader thread only emits Exited after EOF/exit; make sure
            // the child is reaped even if it is still shutting down.
            server.client.shutdown();
            self.status = format!("LSP salió: {lang}");
        }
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
                lsp_client::LspEvent::Message(msg) => self.handle_message_event(&lang, msg),
                lsp_client::LspEvent::Stderr(line) => {
                    log::debug!("LSP {lang} stderr: {line}");
                }
                lsp_client::LspEvent::Exited => {
                    self.handle_exited(&lang);
                }
            }
        }
    }

    fn handle_message_event(&mut self, lang: &str, msg: LspMessage) {
        // Initialize response.
        let mut init_handled = false;
        let mut init_failed = false;
        if let Some(server) = self.servers.get_mut(lang)
            && msg.method.is_none()
            && !server.initialized
            && msg.id.as_ref().and_then(Value::as_i64) == Some(server.init_id)
        {
            init_handled = true;
            if msg.error.is_some() {
                self.status = format!("Error al iniciar {lang}: {:?}", msg.error);
                init_failed = true;
            } else {
                let _ = server.client.send_notification("initialized", json!({}));
                server.initialized = true;
                let pending = std::mem::take(&mut server.pending);
                for call in pending {
                    server.send(&call.method, call.params, call.kind);
                }
            }
        }
        if init_handled {
            if init_failed && let Some(mut server) = self.servers.remove(lang) {
                server.client.shutdown();
            }
            return;
        }

        // Server -> client request.
        if let (Some(method), Some(id)) = (msg.method.as_deref(), msg.id.clone()) {
            let result = match method {
                "workspace/configuration" => {
                    let count = msg
                        .params
                        .as_ref()
                        .and_then(|p| p.get("items"))
                        .and_then(Value::as_array)
                        .map_or(0, Vec::len);
                    json!(vec![Value::Null; count])
                }
                "workspace/applyEdit" => json!({"applied": false}),
                _ => Value::Null,
            };
            if let Some(server) = self.servers.get(lang) {
                let _ = server.client.send_response(id, result);
            }
            return;
        }

        // Notifications (diagnostics, etc.).
        if msg.method.is_some() {
            self.handle_notification(msg);
            return;
        }

        // Responses to our requests.
        let Some(id) = msg.id.as_ref().and_then(Value::as_i64) else {
            return;
        };
        let kind = self
            .servers
            .get_mut(lang)
            .and_then(|server| server.requests.remove(&id));
        let Some(kind) = kind else {
            return;
        };
        let stale = self
            .servers
            .get(lang)
            .is_some_and(|server| kind.is_stale(server));
        if stale {
            self.status = "LSP: respuesta obsoleta descartada (el documento cambió)".into();
            return;
        }
        if let Some(error) = msg.error {
            self.status = format!("LSP error: {error}");
            return;
        }
        if let Some(result) = msg.result {
            self.handle_result(kind, result);
        }
    }

    fn handle_notification(&mut self, msg: LspMessage) {
        if msg.method.as_deref() == Some("textDocument/publishDiagnostics")
            && let Some(params) = msg.params
        {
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
                    let severity = match d.get("severity").and_then(|v| v.as_u64()).unwrap_or(1) {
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
    }

    fn handle_result(&mut self, kind: RequestKind, result: Value) {
        match kind {
            RequestKind::Hover => {
                if let Some(contents) = result.get("contents") {
                    let text = extract_hover_text(contents);
                    if !text.is_empty() {
                        self.last_hover = Some(text);
                    }
                }
            }
            RequestKind::Completion { uri } => {
                let items = result
                    .get("items")
                    .and_then(Value::as_array)
                    .or_else(|| result.as_array())
                    .map(|items| parse_completions(items))
                    .unwrap_or_default();
                self.last_completions = items;
                self.completions_uri = Some(uri);
            }
            RequestKind::Definition => {
                let locations = parse_locations(&result);
                self.last_definition = locations.into_iter().next();
                if self.last_definition.is_none() {
                    self.status = "LSP: sin definición".into();
                }
            }
            RequestKind::References => {
                let locations = parse_locations(&result);
                self.status = format!("LSP: {} referencia(s)", locations.len());
                self.last_locations = locations;
            }
            RequestKind::Formatting { uri, .. } => {
                let edits = result
                    .as_array()
                    .map(|items| parse_text_edits(items))
                    .unwrap_or_default();
                if edits.is_empty() {
                    self.status = "LSP: formato sin cambios".into();
                } else {
                    self.last_format_edits.push(PendingEdits {
                        uri,
                        edits,
                        label: "Formato LSP aplicado".into(),
                    });
                }
            }
            RequestKind::Rename { .. } => {
                let mut pending = Vec::new();
                if let Some(changes) = result.get("changes").and_then(Value::as_object) {
                    for (uri, edits) in changes {
                        let edits = edits
                            .as_array()
                            .map(|items| parse_text_edits(items))
                            .unwrap_or_default();
                        if !edits.is_empty() {
                            pending.push(PendingEdits {
                                uri: uri.clone(),
                                edits,
                                label: "Rename aplicado".into(),
                            });
                        }
                    }
                }
                if let Some(document_changes) =
                    result.get("documentChanges").and_then(Value::as_array)
                {
                    for change in document_changes {
                        let Some(uri) = change.pointer("/textDocument/uri").and_then(Value::as_str)
                        else {
                            continue;
                        };
                        let edits = change
                            .get("edits")
                            .and_then(Value::as_array)
                            .map(|items| parse_text_edits(items))
                            .unwrap_or_default();
                        if !edits.is_empty() {
                            pending.push(PendingEdits {
                                uri: uri.to_string(),
                                edits,
                                label: "Rename aplicado".into(),
                            });
                        }
                    }
                }
                if pending.is_empty() {
                    self.status = "Rename: sin cambios".into();
                } else {
                    let count: usize = pending.iter().map(|p| p.edits.len()).sum();
                    self.status = format!("Rename: {count} ediciones recibidas");
                    self.last_format_edits.extend(pending);
                }
            }
            RequestKind::CodeAction => {
                if let Some(arr) = result.as_array() {
                    self.last_actions = arr
                        .iter()
                        .filter_map(|v| v.get("title").and_then(Value::as_str).map(str::to_string))
                        .collect();
                }
            }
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

fn parse_completions(items: &[Value]) -> Vec<CompletionItem> {
    items
        .iter()
        .take(50)
        .filter_map(|it| {
            let label = it.get("label").and_then(Value::as_str)?.to_string();
            let detail = it
                .get("detail")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let insert_text = it
                .get("insertText")
                .and_then(Value::as_str)
                .or_else(|| it.pointer("/textEdit/newText").and_then(Value::as_str))
                .unwrap_or(&label)
                .to_string();
            Some(CompletionItem {
                label,
                detail,
                insert_text,
            })
        })
        .collect()
}

fn parse_text_edits(items: &[Value]) -> Vec<TextEdit> {
    items
        .iter()
        .filter_map(|e| {
            let start_line = e.pointer("/range/start/line")?.as_u64()? as u32;
            let start_col = e.pointer("/range/start/character")?.as_u64()? as u32;
            let end_line = e.pointer("/range/end/line")?.as_u64()? as u32;
            let end_col = e.pointer("/range/end/character")?.as_u64()? as u32;
            let new_text = e.get("newText")?.as_str()?.to_string();
            Some(TextEdit {
                start_line,
                start_col,
                end_line,
                end_col,
                new_text,
            })
        })
        .collect()
}

fn parse_locations(result: &Value) -> Vec<LspLocation> {
    match result {
        Value::Array(items) => items.iter().filter_map(parse_location).collect(),
        Value::Object(_) => parse_location(result).into_iter().collect(),
        _ => Vec::new(),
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
        .or_else(|| v.pointer("/targetRange/start/line"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let col = v
        .pointer("/range/start/character")
        .or_else(|| v.pointer("/targetSelectionRange/start/character"))
        .or_else(|| v.pointer("/targetRange/start/character"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    Some(LspLocation {
        path: uri_to_path(uri),
        line,
        col,
    })
}

/// Separa un comando configurado en programa y argumentos (split simple por espacios).
pub fn split_command(command: &str) -> (String, Vec<String>) {
    let mut parts = command.split_whitespace();
    let program = parts.next().unwrap_or_default().to_string();
    let args = parts.map(str::to_string).collect();
    (program, args)
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Busca un ejecutable en PATH (o verifica una ruta explícita).
pub fn resolve_program(program: &str) -> Option<PathBuf> {
    let program = program.trim().trim_matches('"');
    if program.is_empty() {
        return None;
    }
    let path = Path::new(program);
    if program.contains('/') || (cfg!(windows) && program.contains('\\')) {
        return is_executable(path).then(|| path.to_path_buf());
    }
    let path_var = std::env::var_os("PATH")?;
    let extensions: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".into())
            .split(';')
            .map(|e| e.to_ascii_lowercase())
            .collect()
    } else {
        Vec::new()
    };
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(program);
        if is_executable(&candidate) {
            return Some(candidate);
        }
        if cfg!(windows) {
            for ext in &extensions {
                let mut name = program.to_string();
                name.push_str(ext);
                let candidate = dir.join(name);
                if is_executable(&candidate) {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

/// Etiqueta legible del lenguaje para mensajes de LSP.
pub fn language_label(lang: &str) -> &'static str {
    match lang {
        "rust" => "Rust",
        "javascript" => "JavaScript",
        "typescript" => "TypeScript",
        "tsx" => "TSX",
        "python" => "Python",
        "go" => "Go",
        "c" => "C",
        "cpp" => "C++",
        "html" => "HTML",
        "css" => "CSS",
        "json" => "JSON",
        "yaml" => "YAML",
        _ => "Lenguaje",
    }
}

/// Instrucciones breves para instalar el servidor LSP de cada lenguaje.
pub fn install_hint(lang: &str) -> &'static str {
    match lang {
        "rust" => {
            "Instalá rust-analyzer (p. ej. `rustup component add rust-analyzer`) y verificá que esté en el PATH."
        }
        "javascript" | "typescript" | "tsx" => {
            "Instalá Node.js y ejecutá `npm install -g typescript typescript-language-server`."
        }
        "python" => "Instalá `pip install python-lsp-server` (comando pylsp).",
        "go" => "Instalá gopls con `go install golang.org/x/tools/gopls@latest`.",
        "c" | "cpp" => "Instalá clangd desde el gestor de paquetes de tu sistema o LLVM.",
        "html" | "css" | "json" => "Instalá `npm install -g vscode-langservers-extracted`.",
        "yaml" => "Instalá `npm install -g yaml-language-server`.",
        _ => "Configurá el comando del servidor LSP en Configuración.",
    }
}

pub fn path_to_uri(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let mut encoded = String::with_capacity(raw.len());
    for byte in raw.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/' | b':') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn uri_to_path(uri: &str) -> PathBuf {
    let s = uri.strip_prefix("file://").unwrap_or(uri);
    let bytes = s.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex_value(bytes[i + 1]), hex_value(bytes[i + 2]))
        {
            decoded.push(high << 4 | low);
            i += 3;
            continue;
        }
        decoded.push(bytes[i]);
        i += 1;
    }
    let decoded = String::from_utf8_lossy(&decoded).replace('\\', "/");
    let decoded = if cfg!(windows) {
        decoded.trim_start_matches('/').to_string()
    } else {
        decoded
    };
    PathBuf::from(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_command_and_resolves_paths() {
        let (program, args) = split_command("typescript-language-server --stdio");
        assert_eq!(program, "typescript-language-server");
        assert_eq!(args, vec!["--stdio"]);
        assert!(resolve_program("comando-que-no-existe-codet-xyz").is_none());
        assert!(resolve_program("").is_none());
        #[cfg(unix)]
        {
            assert!(resolve_program("sh").is_some());
            assert!(resolve_program("/bin/sh").is_some());
        }
    }

    #[test]
    fn install_hints_are_specific() {
        assert!(install_hint("rust").contains("rust-analyzer"));
        assert!(install_hint("python").contains("pylsp"));
        assert!(install_hint("go").contains("gopls"));
        assert_eq!(language_label("typescript"), "TypeScript");
    }

    #[test]
    fn uri_roundtrips_spaces_unicode_and_reserved_chars() {
        let path = PathBuf::from("/tmp/carpeta con espacios/ñandú#1?.rs");
        let uri = path_to_uri(&path);
        assert!(uri.starts_with("file:///tmp/"));
        assert!(!uri.contains(' '));
        assert!(!uri.contains('#'));
        assert!(!uri.contains('?'));
        assert_eq!(uri_to_path(&uri), path);
    }

    #[test]
    fn parses_locations_and_edits() {
        let result = json!([
            {"uri": "file:///tmp/a%20b.rs", "range": {"start": {"line": 2, "character": 4}}},
            {"uri": "file:///tmp/c.rs", "range": {"start": {"line": 0, "character": 0}}}
        ]);
        let locations = parse_locations(&result);
        assert_eq!(locations.len(), 2);
        assert_eq!(locations[0].path, PathBuf::from("/tmp/a b.rs"));
        assert_eq!(locations[0].line, 2);
        let edits = parse_text_edits(&[json!({
            "range": {"start": {"line": 1, "character": 2}, "end": {"line": 1, "character": 3}},
            "newText": "x"
        })]);
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].new_text, "x");
    }
}
