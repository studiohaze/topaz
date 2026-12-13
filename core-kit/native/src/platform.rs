//! Mechanical filesystem operations used by Topaz-authored command policy.
//!
//! Rooted inspection reports canonical path containment. Its alias is a path
//! relative to the canonical root, so symlink aliases share an identity and
//! recorded requests remain relocatable. Distinct hard-link paths remain
//! distinct aliases. This is not an inode identity or an atomic filesystem
//! sandbox against concurrent directory replacement.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use topaz_rt::{CallFuture, RtCx, TpzCall, Value};

use super::{repository_root_text, result_value};

#[derive(Debug)]
pub struct Native;

impl TpzCall for Native {
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn name(&self) -> Option<&str> { Some("native") }
    fn arity(&self) -> usize { 2 }
    fn param_name(&self, index: usize) -> Option<&str> {
        ["operation", "arguments"].get(index).copied()
    }
    fn call(&self, _context: RtCx, arguments: Vec<Value>) -> CallFuture {
        let result = native_arguments(&arguments).map(Value::str);
        Box::pin(async move { Ok(result_value(result)) })
    }
}

fn native_arguments(arguments: &[Value]) -> Result<String, String> {
    let [Value::Str(operation), Value::Array(arguments)] = arguments else {
        return Err("native expects an operation and an array of string arguments".into());
    };
    let arguments = arguments.borrow();
    let arguments = arguments.iter().map(|value| match value {
        Value::Str(value) => Ok(value.to_string()),
        _ => Err("every native operation argument must be a string".to_string()),
    }).collect::<Result<Vec<_>, _>>()?;
    operate(operation, &arguments)
}

fn operate(operation: &str, arguments: &[String]) -> Result<String, String> {
    match (operation, arguments) {
        ("inspect-rooted", [root, relative]) => inspect_rooted(Path::new(root), relative)?.json(),
        ("mkdir", [path]) => make_directory(Path::new(path)),
        ("mkdir-new", [path]) => make_new_directory(Path::new(path)),
        ("rmdir-empty", [path]) => remove_empty_directory(Path::new(path)),
        ("mkdir-parent", [path]) => make_parent(path),
        ("copy-file", [source, destination]) => copy_file(Path::new(source), Path::new(destination)),
        ("file-metadata", [path]) => file_metadata(Path::new(path)),
        ("set-file-mode", [path, mode]) => set_file_mode(Path::new(path), mode),
        ("rename-directory-new", [source, destination]) => rename_directory_new(Path::new(source), Path::new(destination)),
        ("build-target", []) => topaz_rt::json_stringify(&Value::record(vec![
            ("target".into(), Value::str(env!("TOPAZ_CORE_KIT_TARGET"))),
            ("executableSuffix".into(), Value::str(std::env::consts::EXE_SUFFIX)),
        ]), false),
        ("inspect-rooted", _) => Err("inspect-rooted requires a root and a relative path".into()),
        ("mkdir", _) => Err("mkdir requires one directory path".into()),
        ("mkdir-new", _) => Err("mkdir-new requires one directory path".into()),
        ("rmdir-empty", _) => Err("rmdir-empty requires one directory path".into()),
        ("mkdir-parent", _) => Err("mkdir-parent requires one output file path".into()),
        ("copy-file", _) => Err("copy-file requires source and destination paths".into()),
        ("file-metadata", _) => Err("file-metadata requires one file path".into()),
        ("set-file-mode", _) => Err("set-file-mode requires one file path and a mode".into()),
        ("rename-directory-new", _) => Err("rename-directory-new requires source and destination directory paths".into()),
        ("build-target", _) => Err("build-target accepts no arguments".into()),
        _ => Err(format!("unknown native operation `{operation}`")),
    }
}

#[derive(Debug)]
struct Inspection {
    status: &'static str,
    path: String,
    kind: &'static str,
    alias: String,
    reason: String,
}

impl Inspection {
    fn unavailable(status: &'static str, reason: impl Into<String>) -> Self {
        Self { status, path: String::new(), kind: "other", alias: String::new(), reason: reason.into() }
    }

    fn json(self) -> Result<String, String> {
        topaz_rt::json_stringify(&Value::record(vec![
            ("status".into(), Value::str(self.status)),
            ("path".into(), Value::str(self.path)),
            ("kind".into(), Value::str(self.kind)),
            ("alias".into(), Value::str(self.alias)),
            ("reason".into(), Value::str(self.reason)),
        ]), false)
    }
}

fn logical_relative(path: &str) -> Result<PathBuf, String> {
    if path.is_empty() || path == "." { return Ok(PathBuf::new()); }
    if path.contains('\\') || path.contains(':') || path.bytes().any(|byte| byte < 32 || byte == 127) {
        return Err("inspect-rooted requires a relative slash-delimited logical path".into());
    }
    let mut relative = PathBuf::new();
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err("inspect-rooted rejects absolute, empty and traversal path segments".into());
        }
        relative.push(segment);
    }
    Ok(relative)
}

fn inspect_rooted(root: &Path, logical_path: &str) -> Result<Inspection, String> {
    let relative = logical_relative(logical_path)?;
    let root = match root.canonicalize() {
        Ok(path) => path,
        Err(error) => return Ok(Inspection::unavailable("unreadable", format!("cannot resolve root: {error}"))),
    };
    match fs::metadata(&root) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => return Ok(Inspection::unavailable("unreadable", "inspection root is not a directory")),
        Err(error) => return Ok(Inspection::unavailable("unreadable", format!("cannot inspect root: {error}"))),
    }
    let mut existing = root.join(relative);
    let mut missing = Vec::new();
    loop {
        match fs::symlink_metadata(&existing) {
            Ok(_) => {
                // Resolve the nearest existing ancestor before appending any
                // missing suffix. A missing child below an escaping link must
                // never be reported as an inside missing file.
                let canonical = match existing.canonicalize() {
                    Ok(path) => path,
                    Err(error) => return Ok(Inspection::unavailable("unreadable", format!("cannot resolve path: {error}"))),
                };
                if !canonical.starts_with(&root) {
                    return Ok(Inspection::unavailable("outside", "path resolves outside the selected root"));
                }
                let metadata = match fs::metadata(&canonical) {
                    Ok(metadata) => metadata,
                    Err(error) => return Ok(Inspection::unavailable("unreadable", format!("cannot inspect path: {error}"))),
                };
                if !missing.is_empty() && !metadata.is_dir() {
                    return Ok(Inspection::unavailable("unreadable", "a path ancestor is not a directory"));
                }
                let present = missing.is_empty();
                let mut resolved = canonical;
                for segment in missing.iter().rev() { resolved.push(segment); }
                let path = match repository_root_text(&resolved) {
                    Ok(path) => path,
                    Err(reason) => return Ok(Inspection::unavailable("unreadable", reason)),
                };
                let alias = if present {
                    let relative = resolved.strip_prefix(&root)
                        .map_err(|_| "resolved path lost its root containment".to_string())?;
                    match repository_root_text(relative) {
                        Ok(path) => path,
                        Err(reason) => return Ok(Inspection::unavailable("unreadable", reason)),
                    }
                } else {
                    String::new()
                };
                let kind = if !present { "other" }
                    else if metadata.is_file() { "file" }
                    else if metadata.is_dir() { "directory" }
                    else { "other" };
                return Ok(Inspection {
                    status: if present { "present" } else { "missing" },
                    path, kind, alias, reason: String::new(),
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if existing == root {
                    return Ok(Inspection::unavailable("unreadable", "inspection root disappeared"));
                }
                let name = existing.file_name()
                    .ok_or_else(|| "cannot inspect a path without a final component".to_string())?
                    .to_os_string();
                missing.push(name);
                if !existing.pop() || !existing.starts_with(&root) {
                    return Ok(Inspection::unavailable("outside", "path ancestor is outside the selected root"));
                }
            }
            Err(error) => return Ok(Inspection::unavailable("unreadable", format!("cannot inspect path: {error}"))),
        }
    }
}

fn make_directory(path: &Path) -> Result<String, String> {
    if path.as_os_str().is_empty() { return Err("mkdir requires a nonempty path".into()); }
    fs::create_dir_all(path).map_err(|error| format!("cannot create directory: {error}"))?;
    let canonical = path.canonicalize().map_err(|error| format!("cannot resolve directory: {error}"))?;
    repository_root_text(&canonical)
}

fn make_new_directory(path: &Path) -> Result<String, String> {
    if path.as_os_str().is_empty() { return Err("mkdir-new requires a nonempty path".into()); }
    // The exclusive OS operation decides ownership. An existence check followed
    // by recursive creation would let two callers claim the same directory.
    fs::create_dir(path).map_err(|error| format!("cannot create new directory: {error}"))?;
    let canonical = path.canonicalize().map_err(|error| format!("cannot resolve new directory: {error}"))?;
    repository_root_text(&canonical)
}

fn remove_empty_directory(path: &Path) -> Result<String, String> {
    if path.as_os_str().is_empty() { return Err("rmdir-empty requires a nonempty path".into()); }
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect empty directory: {error}"))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("rmdir-empty requires a directory without a symlink".into());
    }
    // Never remove contents or infer lock ownership. The Topaz caller selects
    // the directory and decides whether it owns the entry it is releasing.
    fs::remove_dir(path).map_err(|error| format!("cannot remove empty directory: {error}"))?;
    Ok("removed".into())
}

fn rename_directory_new(source: &Path, destination: &Path) -> Result<String, String> {
    if source.as_os_str().is_empty() || destination.as_os_str().is_empty() {
        return Err("rename-directory-new requires nonempty paths".into());
    }
    let metadata = fs::symlink_metadata(source)
        .map_err(|error| format!("cannot inspect rename source: {error}"))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("rename source must be a real directory".into());
    }
    let source = source.canonicalize()
        .map_err(|error| format!("cannot resolve rename source: {error}"))?;
    let name = destination.file_name().ok_or("rename destination requires a final directory name")?;
    let parent = destination.parent().filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent.canonicalize()
        .map_err(|error| format!("cannot resolve rename destination parent: {error}"))?;
    if source.parent() != Some(parent.as_path()) {
        return Err("rename-directory-new requires sibling directories on the same filesystem".into());
    }
    let destination = parent.join(name);
    match fs::symlink_metadata(&destination) {
        Ok(_) => return Err("rename destination already exists".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot inspect rename destination: {error}")),
    }
    let text = repository_root_text(&destination)?;
    // The Topaz caller holds the target's exclusive installation lock. Moving
    // a completed sibling is one filesystem rename, not a copy into an active
    // installation. The existence check is not a defence against an unrelated
    // process replacing directory entries outside that cooperative lock.
    fs::rename(&source, &destination)
        .map_err(|error| format!("cannot rename completed directory: {error}"))?;
    Ok(text)
}

fn make_parent(text: &str) -> Result<String, String> {
    let path = Path::new(text);
    let name = text.rsplit(std::path::is_separator).next().unwrap_or("");
    if name.is_empty() || name == "." || name == ".." || path.file_name().is_none() {
        return Err("mkdir-parent requires a path ending in a file name".into());
    }
    let parent = path.parent().filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    make_directory(parent)
}

fn regular_file_metadata(path: &Path) -> Result<(PathBuf, fs::Metadata), String> {
    if path.as_os_str().is_empty() { return Err("file metadata requires a nonempty path".into()); }
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect file metadata: {error}"))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err("file metadata requires a regular file without a symlink".into());
    }
    let canonical = path.canonicalize()
        .map_err(|error| format!("cannot resolve file metadata path: {error}"))?;
    Ok((canonical, metadata))
}

fn file_metadata_json(path: &Path, metadata: &fs::Metadata) -> Result<String, String> {
    let bytes = i64::try_from(metadata.len()).map_err(|_| "file size exceeds the native integer range")?;
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        format!("{:04o}", metadata.permissions().mode() & 0o7777)
    };
    #[cfg(not(unix))]
    let mode = String::new();
    topaz_rt::json_stringify(&Value::record(vec![
        ("path".into(), Value::str(repository_root_text(path)?)),
        ("bytes".into(), Value::Int(bytes)),
        ("mode".into(), Value::str(mode)),
    ]), true)
}

fn file_metadata(path: &Path) -> Result<String, String> {
    let (canonical, metadata) = regular_file_metadata(path)?;
    file_metadata_json(&canonical, &metadata)
}

fn set_file_mode(path: &Path, mode: &str) -> Result<String, String> {
    if mode != "0644" && mode != "0755" {
        return Err("set-file-mode accepts only 0644 or 0755".into());
    }
    let (canonical, metadata) = regular_file_metadata(path)?;
    // Admit the reported path and integer size before changing permissions.
    file_metadata_json(&canonical, &metadata)?;
    let permissions = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::Permissions::from_mode(if mode == "0644" { 0o644 } else { 0o755 })
        }
        #[cfg(windows)]
        {
            if mode == "0755" {
                return Err("set-file-mode cannot apply Unix executable mode 0755 on Windows".into());
            }
            let mut permissions = metadata.permissions();
            permissions.set_readonly(false);
            permissions
        }
        #[cfg(not(any(unix, windows)))]
        {
            return Err("set-file-mode is unsupported on this platform".into());
        }
    };
    fs::set_permissions(&canonical, permissions)
        .map_err(|error| format!("cannot set file mode: {error}"))?;
    file_metadata(&canonical)
}

static COPY_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn copy_file(source: &Path, destination: &Path) -> Result<String, String> {
    if source.as_os_str().is_empty() || destination.as_os_str().is_empty() {
        return Err("copy-file requires nonempty source and destination paths".into());
    }
    let source_metadata = fs::symlink_metadata(source)
        .map_err(|error| format!("cannot inspect copy source: {error}"))?;
    if !source_metadata.is_file() || source_metadata.file_type().is_symlink() {
        return Err("copy source must be a regular file without a symlink".into());
    }
    let canonical_source = source.canonicalize()
        .map_err(|error| format!("cannot resolve copy source: {error}"))?;
    match fs::symlink_metadata(destination) {
        Ok(metadata) => {
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err("copy destination must be a regular file without a symlink".into());
            }
            let canonical_destination = destination.canonicalize()
                .map_err(|error| format!("cannot resolve copy destination: {error}"))?;
            if canonical_source == canonical_destination {
                return Err("copy source and destination identify the same file".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if source_metadata.dev() == metadata.dev() && source_metadata.ino() == metadata.ino() {
                    return Err("copy source and destination identify the same file".into());
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("cannot inspect copy destination: {error}")),
    }
    let parent = destination.parent().filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent.canonicalize().map_err(|error| format!("cannot resolve copy directory: {error}"))?;
    let name = destination.file_name().ok_or("copy destination requires a file name")?;
    let destination = parent.join(name);
    // Admit the return path before replacing a previous file. Its parent may
    // resolve through a symlink to a path that Topaz cannot represent.
    let destination_text = repository_root_text(&destination)?;

    // Copy into a private sibling before replacing the destination. This
    // preserves source bytes even when destination has a hard link to source
    // on a platform where std does not expose a stable file identity API.
    let temporary = loop {
        let sequence = COPY_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(".topaz-copy-{}-{sequence}", std::process::id()));
        match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => { drop(file); break path; }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("cannot prepare copy destination: {error}")),
        }
    };
    let copied = fs::copy(&canonical_source, &temporary)
        .map_err(|error| format!("cannot copy file: {error}"))
        .and_then(|_| fs::rename(&temporary, &destination)
            .map_err(|error| format!("cannot replace copy destination: {error}")));
    if let Err(error) = copied {
        return match fs::remove_file(&temporary) {
            Ok(()) => Err(error),
            Err(cleanup) => Err(format!("{error}; cannot remove temporary copy: {cleanup}")),
        };
    }
    Ok(destination_text)
}
