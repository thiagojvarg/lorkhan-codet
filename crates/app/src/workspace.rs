use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub depth: usize,
}

pub fn read_dir_tree(root: &Path, max_depth: usize) -> Vec<FileEntry> {
    let mut out = Vec::new();
    read_dir_tree_inner(root, 0, max_depth, &mut out);
    out
}

fn is_ignored_name(name: &str) -> bool {
    matches!(name, ".git" | "target" | "node_modules")
}

fn read_dir_tree_inner(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<FileEntry>) {
    if depth > max_depth {
        return;
    }
    let mut entries: Vec<_> = match fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(|e| e.ok()).collect(),
        Err(_) => return,
    };
    entries.sort_by(|a, b| {
        let ad = a.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let bd = b.file_type().map(|t| t.is_dir()).unwrap_or(false);
        bd.cmp(&ad).then_with(|| {
            a.file_name()
                .to_string_lossy()
                .to_lowercase()
                .cmp(&b.file_name().to_string_lossy().to_lowercase())
        })
    });
    for e in entries {
        let path = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if is_ignored_name(&name) {
            continue;
        }
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        out.push(FileEntry {
            path: path.clone(),
            name,
            is_dir,
            depth,
        });
        if is_dir {
            read_dir_tree_inner(&path, depth + 1, max_depth, out);
        }
    }
}

pub fn list_files_recursive(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_files(root, &mut out, 0);
    out.sort();
    out
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 8 {
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return,
    };
    for e in entries.flatten() {
        let path = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if is_ignored_name(&name) {
            continue;
        }
        let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            collect_files(&path, out, depth + 1);
        } else {
            out.push(path);
        }
    }
}

/// List project files, respecting `.gitignore` when the workspace is a Git repository.
pub fn list_project_files(root: &Path) -> Vec<PathBuf> {
    if root.join(".git").exists()
        && let Ok(output) = Command::new("git")
            .args([
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
            ])
            .current_dir(root)
            .output()
        && output.status.success()
    {
        let mut files: Vec<PathBuf> = output
            .stdout
            .split(|&b| b == 0)
            .filter(|part| !part.is_empty())
            .map(|part| {
                #[cfg(unix)]
                {
                    use std::ffi::OsStr;
                    use std::os::unix::ffi::OsStrExt;
                    root.join(Path::new(OsStr::from_bytes(part)))
                }
                #[cfg(not(unix))]
                {
                    root.join(String::from_utf8_lossy(part).as_ref())
                }
            })
            .filter(|path| path.is_file())
            .collect();
        files.sort();
        files.dedup();
        return files;
    }
    list_files_recursive(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "lorkhan-workspace-{name}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn project_files_respect_gitignore_when_git_is_available() {
        let root = temp_dir("gitignore");
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(&root)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        };
        if !git(&["init", "-q"]) {
            let _ = fs::remove_dir_all(&root);
            return;
        }
        let _ = git(&["config", "user.email", "test@example.com"]);
        let _ = git(&["config", "user.name", "Test"]);
        fs::write(root.join(".gitignore"), "ignored.txt\ntarget/\n").unwrap();
        fs::write(root.join("visible.txt"), "ok").unwrap();
        fs::write(root.join("ignored.txt"), "no").unwrap();
        fs::create_dir_all(root.join("target")).unwrap();
        fs::write(root.join("target/build.out"), "no").unwrap();
        let files = list_project_files(&root);
        assert!(files.iter().any(|p| p.ends_with("visible.txt")));
        assert!(!files.iter().any(|p| p.ends_with("ignored.txt")));
        assert!(!files.iter().any(|p| p.starts_with(root.join("target"))));
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn project_files_preserve_non_utf8_git_paths() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;
        let root = temp_dir("nonutf8");
        let git = |args: &[&str]| {
            Command::new("git")
                .args(args)
                .current_dir(&root)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        };
        if !git(&["init", "-q"]) {
            let _ = fs::remove_dir_all(&root);
            return;
        }
        let name = OsString::from_vec(b"raw-\xff.txt".to_vec());
        fs::write(root.join(&name), "ok").unwrap();
        let files = list_project_files(&root);
        assert!(
            files
                .iter()
                .any(|p| p.file_name() == Some(name.as_os_str()))
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tree_and_recursive_listing_skip_build_and_vcs_dirs() {
        let root = temp_dir("skip");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("target")).unwrap();
        fs::create_dir_all(root.join("node_modules")).unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::create_dir_all(root.join(".commandcode")).unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(root.join("target/out.bin"), "x").unwrap();
        fs::write(root.join("node_modules/pkg.js"), "x").unwrap();
        fs::write(root.join(".commandcode/settings.json"), "{}").unwrap();

        let tree = read_dir_tree(&root, 8);
        let names: Vec<_> = tree.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&"src"));
        assert!(names.contains(&".commandcode"));
        assert!(!names.contains(&"target"));
        assert!(!names.contains(&"node_modules"));
        assert!(!names.contains(&".git"));

        let files = list_files_recursive(&root);
        assert!(files.iter().any(|p| p.ends_with("src/main.rs")));
        assert!(
            files
                .iter()
                .any(|p| p.ends_with(".commandcode/settings.json"))
        );
        assert!(!files.iter().any(|p| p.starts_with(root.join("target"))));
        assert!(
            !files
                .iter()
                .any(|p| p.starts_with(root.join("node_modules")))
        );
        let _ = fs::remove_dir_all(&root);
    }
}
