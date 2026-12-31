//! Diagnóstico local y registro de crashes. Sin telemetría ni envío de datos:
//! todo queda en el equipo del usuario.

use crate::config::Config;
use crate::fs_utils::ensure_private_dir;
use crate::lsp;
use std::io::Write;
use std::path::{Path, PathBuf};

const MAX_CRASH_LOG_BYTES: u64 = 512 * 1024;

/// Ruta del registro local de crashes/panics.
pub fn crash_log_path() -> PathBuf {
    dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("codet")
        .join("crash.log")
}

fn append_private(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        let _ = ensure_private_dir(parent);
    }
    // Evitar que el registro crezca sin límite: rotar una vez al superar el tope.
    if let Ok(meta) = std::fs::metadata(path)
        && meta.len() > MAX_CRASH_LOG_BYTES
    {
        let backup = path.with_extension("log.old");
        let _ = std::fs::rename(path, backup);
    }
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    if let Ok(mut file) = options.open(path) {
        let _ = file.write_all(bytes);
        let _ = file.flush();
    }
}

/// Instala un hook de panic que guarda un reporte local antes de mostrar el error.
pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let message = if let Some(text) = payload.downcast_ref::<&str>() {
            (*text).to_string()
        } else if let Some(text) = payload.downcast_ref::<String>() {
            text.clone()
        } else {
            "panic desconocido".to_string()
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "desconocida".to_string());
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let backtrace = std::backtrace::Backtrace::force_capture();
        let entry = format!(
            "=== Lorkhan Codet {} — panic ===\ntimestamp_unix: {timestamp}\nos: {} {}\nubicacion: {location}\nmensaje: {message}\n\n{backtrace}\n\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
        );
        append_private(&crash_log_path(), entry.as_bytes());
        default_hook(info);
    }));
}

/// Genera un resumen de diagnóstico para mostrar o copiar en un reporte.
pub fn collect_diagnostics(config: &Config) -> String {
    let mut out = String::new();
    out.push_str(&format!("Lorkhan Codet {}\n", env!("CARGO_PKG_VERSION")));
    out.push_str(&format!(
        "Sistema: {} {}\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    out.push_str(&format!("Configuración: {}\n", Config::path().display()));
    out.push_str(&format!(
        "Registro de crashes: {}\n",
        crash_log_path().display()
    ));
    out.push_str(&format!(
        "Shell del terminal: {}\n",
        crate::terminal::default_shell(&config.terminal_shell)
    ));
    out.push_str("\nServidores LSP:\n");
    for lang in [
        "rust",
        "typescript",
        "python",
        "go",
        "c",
        "html",
        "css",
        "json",
        "yaml",
    ] {
        let Some((command, _)) = lsp::LspManager::server_command(lang, config) else {
            continue;
        };
        let (program, _) = lsp::split_command(&command);
        let status = match lsp::resolve_program(&program) {
            Some(path) => format!("disponible ({})", path.display()),
            None => "no encontrado".to_string(),
        };
        out.push_str(&format!(
            "  - {}: {} -> {}\n",
            lsp::language_label(lang),
            program,
            status
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_include_version_paths_and_lsp_status() {
        let info = collect_diagnostics(&Config::default());
        assert!(info.contains(env!("CARGO_PKG_VERSION")));
        assert!(info.contains("Configuración:"));
        assert!(info.contains("Servidores LSP:"));
        assert!(info.contains("Rust:"));
        assert!(info.contains("Registro de crashes:"));
        assert!(crash_log_path().ends_with("codet/crash.log"));
    }

    #[test]
    fn append_private_creates_file_and_appends() {
        let dir = std::env::temp_dir().join(format!(
            "codet-diag-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let path = dir.join("crash.log");
        append_private(&path, b"uno\n");
        append_private(&path, b"dos\n");
        let contents = std::fs::read_to_string(&path).unwrap();
        assert_eq!(contents, "uno\ndos\n");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
