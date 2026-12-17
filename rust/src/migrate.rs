use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);
const USER_DIRS: &[&str] = &[
    "Documents",
    "Pictures",
    "Downloads",
    "Desktop",
    "Music",
    "Videos",
];
const DEFAULT_SKIP: &str = "*Thumbs.db:desktop.ini:System Volume Information:$RECYCLE.BIN:*~";

fn config_path() -> PathBuf {
    std::env::var_os("WERLIST99_MIGRATION_CONF")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/etc/werlist99/migration.conf"))
}

fn skip_patterns() -> Vec<String> {
    let value =
        crate::config::read_key(&config_path(), "SKIP").unwrap_or_else(|| DEFAULT_SKIP.to_owned());
    value
        .split(':')
        .filter(|pattern| !pattern.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn run(args: &[String]) -> Result<i32> {
    let Some(command) = args.first().map(String::as_str) else {
        usage();
        return Ok(0);
    };
    let mount = args.get(1).map(String::as_str).unwrap_or("");
    match command {
        "detect" => detect(),
        "files" => copy_files(mount)?,
        "bookmarks" => import_bookmarks(mount)?,
        "all" => {
            copy_files(mount)?;
            import_bookmarks(mount)?;
        }
        "help" | "--help" | "-h" => usage(),
        _ => usage(),
    }
    Ok(0)
}

fn usage() {
    println!(
        "werlist99-migrate - Windows Migration Assistant\n\
         Usage:\n\
         werlist99-migrate detect              list Windows partitions found\n\
         werlist99-migrate files [mntpoint]    copy Documents/Pictures/Downloads/\n\
                                                  Desktop/Music/Videos -> ~/\n\
         werlist99-migrate bookmarks [mntpoint] import Chrome/Edge bookmarks -> Firefox\n\
         werlist99-migrate all [mntpoint]      files + bookmarks"
    );
}

fn detect() {
    println!("== Scanning for Windows partitions...");
    let mut found = false;
    for device in windows_partitions() {
        let Some(filesystem) = blkid_value(&device, "TYPE") else {
            continue;
        };
        if !is_ntfs(&filesystem) {
            continue;
        }
        let label = blkid_value(&device, "LABEL").unwrap_or_default();
        println!(
            "  Windows: {}  ({filesystem})  label={}",
            device.display(),
            if label.is_empty() {
                "none"
            } else {
                label.as_str()
            }
        );
        found = true;
    }
    if !found {
        println!("  no Windows (NTFS) partition found");
    }
}

fn windows_partitions() -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir("/dev") else {
        return Vec::new();
    };
    let mut devices = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        if !is_partition_name(name) {
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileTypeExt;
            if !entry.file_type().is_ok_and(|kind| kind.is_block_device()) {
                continue;
            }
        }
        devices.push(path);
    }
    devices.sort();
    devices
}

fn is_partition_name(name: &str) -> bool {
    if let Some(rest) = name.strip_prefix("sd").or_else(|| name.strip_prefix("vd")) {
        let rest = rest.as_bytes();
        return rest.len() >= 2
            && rest[0].is_ascii_lowercase()
            && rest[1..].iter().all(|byte| byte.is_ascii_digit());
    }
    if let Some(rest) = name.strip_prefix("nvme") {
        let Some((controller, rest)) = rest.split_once('n') else {
            return false;
        };
        let Some((namespace, partition)) = rest.split_once('p') else {
            return false;
        };
        return !controller.is_empty()
            && controller.bytes().all(|byte| byte.is_ascii_digit())
            && !namespace.is_empty()
            && namespace.bytes().all(|byte| byte.is_ascii_digit())
            && !partition.is_empty()
            && partition.bytes().all(|byte| byte.is_ascii_digit());
    }
    false
}

fn blkid_value(device: &Path, field: &str) -> Option<String> {
    let output = Command::new("blkid")
        .args(["-o", "value", "-s", field])
        .arg(device)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn is_ntfs(filesystem: &str) -> bool {
    matches!(filesystem, "ntfs" | "ntfs3" | "fuseblk")
}

fn mount_windows(requested: &str) -> Result<PathBuf> {
    let path = Path::new(requested);
    if !requested.is_empty() && path.is_dir() {
        return Ok(path.to_path_buf());
    }
    for device in windows_partitions() {
        let Some(filesystem) = blkid_value(&device, "TYPE") else {
            continue;
        };
        if !is_ntfs(&filesystem) {
            continue;
        }
        let mountpoint = temporary_directory("werlist99-win")?;
        let mounted = Command::new("mount")
            .args(["-t", &filesystem, "-o", "ro"])
            .arg(&device)
            .arg(&mountpoint)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if mounted {
            return Ok(mountpoint);
        }
        let _ = fs::remove_dir(&mountpoint);
    }
    bail!("no Windows partition mounted (try: werlist99-migrate detect)")
}

fn find_windows_home(mountpoint: &Path) -> Option<PathBuf> {
    let users = mountpoint.join("Users");
    let mut candidates: Vec<PathBuf> = fs::read_dir(users)
        .ok()?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            !matches!(name, "Public" | "Default" | "Default User" | "All Users")
        })
        .collect();
    candidates.sort();
    candidates.into_iter().next()
}

fn copy_files(requested_mount: &str) -> Result<()> {
    let mountpoint = mount_windows(requested_mount)?;
    let source = find_windows_home(&mountpoint).with_context(|| {
        format!(
            "no Windows user folder under {}/Users",
            mountpoint.display()
        )
    })?;
    println!("== Migrating files from: {}", source.display());
    let patterns = skip_patterns();
    let home = crate::util::home_dir();
    let mut copied = 0usize;
    let mut skipped = 0usize;

    for directory in USER_DIRS {
        let source_dir = source.join(*directory);
        if !source_dir.is_dir() {
            continue;
        }
        let destination = home.join(*directory);
        fs::create_dir_all(&destination)
            .with_context(|| format!("creating {}", destination.display()))?;
        println!("  -> ~/{directory}");
        if crate::util::command_exists("rsync") {
            let before = count_entries(&destination);
            let mut command = Command::new("rsync");
            command
                .args(["-a", "--ignore-existing", "--info=progress2"])
                .arg("--no-motd");
            for pattern in &patterns {
                command.arg("--exclude").arg(pattern);
            }
            let mut source_arg = source_dir.as_os_str().to_owned();
            source_arg.push("/");
            let mut destination_arg = destination.as_os_str().to_owned();
            destination_arg.push("/");
            let _ = command
                .arg(source_arg)
                .arg(destination_arg)
                .stderr(Stdio::null())
                .status();
            let after = count_entries(&destination);
            copied = copied.saturating_add(after.saturating_sub(before));
        } else {
            let entries = fs::read_dir(&source_dir)
                .with_context(|| format!("reading {}", source_dir.display()))?;
            for entry in entries.flatten() {
                let source_item = entry.path();
                let name = source_item
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default();
                if patterns.iter().any(|pattern| glob_matches(pattern, name)) {
                    skipped += 1;
                    continue;
                }
                let destination_item = destination.join(name);
                if destination_item.exists() {
                    continue;
                }
                let status = Command::new("cp")
                    .arg("-a")
                    .arg(&source_item)
                    .arg(&destination)
                    .stderr(Stdio::null())
                    .status();
                if matches!(status, Ok(status) if status.success()) {
                    copied += 1;
                }
            }
        }
    }
    println!("== Files migrated (copied: {copied} new, skipped: {skipped}; existing files kept)");
    Ok(())
}

fn count_entries(directory: &Path) -> usize {
    let Ok(entries) = fs::read_dir(directory) else {
        return 0;
    };
    let mut count = 0;
    for entry in entries.flatten() {
        count += 1;
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            count += count_entries(&entry.path());
        }
    }
    count
}

fn glob_matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let mut previous = vec![false; text.len() + 1];
    previous[0] = true;
    for token in pattern {
        let mut next = vec![false; text.len() + 1];
        match token {
            '*' => {
                next[0] = previous[0];
                for index in 1..=text.len() {
                    next[index] = previous[index] || next[index - 1];
                }
            }
            '?' => {
                for index in 1..=text.len() {
                    next[index] = previous[index - 1];
                }
            }
            literal => {
                for index in 1..=text.len() {
                    next[index] = previous[index - 1] && text[index - 1] == literal;
                }
            }
        }
        previous = next;
    }
    previous[text.len()]
}

fn import_bookmarks(requested_mount: &str) -> Result<()> {
    let mountpoint = mount_windows(requested_mount)?;
    let source = find_windows_home(&mountpoint).with_context(|| {
        format!(
            "no Windows user folder under {}/Users",
            mountpoint.display()
        )
    })?;
    let candidates = [
        source.join("AppData/Local/Google/Chrome/User Data/Default/Bookmarks"),
        source.join("AppData/Local/Microsoft/Edge/User Data/Default/Bookmarks"),
    ];

    let mut lines = vec![
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>".to_owned(),
        "<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">".to_owned(),
        "<TITLE>Bookmarks</TITLE>".to_owned(),
        "<H1>Bookmarks</H1>".to_owned(),
        "<DL><p>".to_owned(),
    ];
    let mut converted = 0;
    for file in candidates.iter().filter(|file| file.is_file()) {
        println!("== Importing: {}", file.display());
        let parsed = match fs::read(file)
            .with_context(|| format!("reading {}", file.display()))
            .and_then(|bytes| {
                serde_json::from_slice::<Value>(&bytes).context("invalid bookmark JSON")
            }) {
            Ok(value) => value,
            Err(error) => {
                eprintln!("  !! cannot parse {}: {error:#}", file.display());
                continue;
            }
        };
        let Some(roots) = parsed.get("roots").and_then(Value::as_object) else {
            continue;
        };
        for root_name in ["bookmark_bar", "other", "synced"] {
            if let Some(root) = roots.get(root_name) {
                render_bookmark(root, 1, &mut lines);
            }
        }
        println!(
            "  converted {} bookmarks",
            if file.to_string_lossy().contains("Chrome") {
                "chrome"
            } else {
                "edge"
            }
        );
        converted += 1;
    }

    if converted == 0 {
        eprintln!("!! no Chrome/Edge bookmarks found");
        return Ok(());
    }
    lines.push("</DL><p>".to_owned());
    let output = crate::util::home_dir().join("Desktop/windows-bookmarks.html");
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    let mut html = lines.join("\n");
    html.push('\n');
    fs::write(&output, html).with_context(|| format!("writing {}", output.display()))?;
    println!("== Bookmarks exported: {}", output.display());
    println!("   (Firefox: Bookmarks -> Import and Backup -> Import Bookmarks from HTML)");
    Ok(())
}

fn render_bookmark(node: &Value, depth: usize, output: &mut Vec<String>) {
    let name = node.get("name").and_then(Value::as_str).unwrap_or_default();
    match node.get("type").and_then(Value::as_str) {
        Some("folder") => {
            output.push(format!(
                "{}<DT><H3>{}</H3>",
                "  ".repeat(depth),
                html_escape(name)
            ));
            output.push(format!("{}<DL><p>", "  ".repeat(depth)));
            if let Some(children) = node.get("children").and_then(Value::as_array) {
                for child in children {
                    render_bookmark(child, depth + 1, output);
                }
            }
            output.push(format!("{}</DL><p>", "  ".repeat(depth)));
        }
        Some("url") => {
            let url = node.get("url").and_then(Value::as_str).unwrap_or_default();
            let label = if name.is_empty() { url } else { name };
            output.push(format!(
                "{}<DT><A HREF=\"{}\">{}</A>",
                "  ".repeat(depth),
                html_escape(url),
                html_escape(label)
            ));
        }
        _ => {}
    }
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

fn temporary_directory(prefix: &str) -> Result<PathBuf> {
    for _ in 0..100 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("{prefix}-{}-{sequence}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(error).with_context(|| format!("creating {}", path.display()))
            }
        }
    }
    bail!("could not create temporary migration directory")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn migration_globs_match_wildcards() {
        assert!(glob_matches("*Thumbs.db", "Thumbs.db"));
        assert!(glob_matches("*Thumbs.db", "folder-Thumbs.db"));
        assert!(glob_matches("desktop.ini", "desktop.ini"));
        assert!(!glob_matches("desktop.ini", "Desktop.ini"));
    }

    #[test]
    fn bookmark_export_escapes_html_and_url_attributes() {
        let node = json!({"type":"url", "name":"A < B", "url":"https://example.test/?a=1&b=\"x\""});
        let mut lines = Vec::new();
        render_bookmark(&node, 1, &mut lines);
        assert_eq!(
            lines[0],
            "  <DT><A HREF=\"https://example.test/?a=1&amp;b=&quot;x&quot;\">A &lt; B</A>"
        );
    }

    #[test]
    fn partition_pattern_recognizes_supported_device_names() {
        assert!(is_partition_name("sda1"));
        assert!(is_partition_name("nvme0n1p2"));
        assert!(is_partition_name("vdb4"));
        assert!(!is_partition_name("sda"));
        assert!(!is_partition_name("nvme0n1"));
    }
}
