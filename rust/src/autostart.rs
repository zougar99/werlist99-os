use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
struct DesktopEntry {
    name: String,
    comment: String,
    exec: String,
    enabled: bool,
}

pub fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str).unwrap_or("help") {
        "list" => list(),
        "disable" => {
            let id = required(args, 1, "usage: werlist99 autostart disable <desktop-id>")?;
            set_desktop_enabled(id, false)?;
            Ok(0)
        }
        "enable" => {
            let id = required(args, 1, "usage: werlist99 autostart enable <desktop-id>")?;
            set_desktop_enabled(id, true)?;
            Ok(0)
        }
        "service-disable" => {
            let unit = required(
                args,
                1,
                "usage: werlist99 autostart service-disable <user.service>",
            )?;
            set_user_service_enabled(unit, false)?;
            Ok(0)
        }
        "service-enable" => {
            let unit = required(
                args,
                1,
                "usage: werlist99 autostart service-enable <user.service>",
            )?;
            set_user_service_enabled(unit, true)?;
            Ok(0)
        }
        "help" | "--help" | "-h" => {
            usage();
            Ok(0)
        }
        other => bail!("unknown autostart action: {other}; run werlist99 autostart help"),
    }
}

fn required<'a>(args: &'a [String], index: usize, message: &str) -> Result<&'a str> {
    args.get(index)
        .map(String::as_str)
        .ok_or_else(|| anyhow::anyhow!("{}", message))
}

fn usage() {
    println!(
        "Werlist99 autostart manager\n\
         Usage:\n\
         werlist99 autostart list\n\
         werlist99 autostart disable <desktop-id>\n\
         werlist99 autostart enable <desktop-id>\n\
         werlist99 autostart service-disable <user.service>\n\
         werlist99 autostart service-enable <user.service>\n\
         Only user-scope entries and systemd user services are changed."
    );
}

fn user_config_home() -> PathBuf {
    crate::util::xdg_config_home()
}

fn user_state_home() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::util::home_dir().join(".local/state"))
}

fn user_autostart_dir() -> PathBuf {
    user_config_home().join("autostart")
}

fn state_dir() -> PathBuf {
    user_state_home().join("werlist99/autostart")
}

fn system_autostart_dirs() -> Vec<PathBuf> {
    let config_dirs = std::env::var_os("XDG_CONFIG_DIRS")
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| "/etc/xdg".to_owned());
    config_dirs
        .split(':')
        .filter(|path| !path.is_empty())
        .map(|path| PathBuf::from(path).join("autostart"))
        .chain(std::iter::once(PathBuf::from("/usr/share/xdg/autostart")))
        .collect()
}

fn all_autostart_dirs() -> Vec<PathBuf> {
    std::iter::once(user_autostart_dir())
        .chain(system_autostart_dirs())
        .collect()
}

fn desktop_entries() -> Result<BTreeMap<String, (PathBuf, DesktopEntry)>> {
    let mut entries = BTreeMap::new();
    for directory in all_autostart_dirs() {
        let Ok(items) = fs::read_dir(&directory) else {
            continue;
        };
        for item in items.flatten() {
            let path = item.path();
            let Some(id) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !valid_desktop_id(id) || !path.is_file() {
                continue;
            }
            let Ok(contents) = fs::read_to_string(&path) else {
                continue;
            };
            if let Some(entry) = parse_desktop_entry(&contents) {
                entries.entry(id.to_owned()).or_insert((path, entry));
            }
        }
    }
    Ok(entries)
}

fn parse_desktop_entry(contents: &str) -> Option<DesktopEntry> {
    let mut in_entry = false;
    let mut saw_entry = false;
    let mut name = String::new();
    let mut comment = String::new();
    let mut exec = String::new();
    let mut hidden = false;
    let mut explicitly_disabled = false;
    for raw in contents.lines() {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            saw_entry |= in_entry;
            continue;
        }
        if !in_entry || line.starts_with('#') {
            continue;
        }
        if let Some(value) = line.strip_prefix("Name=") {
            if name.is_empty() {
                name = value.to_owned();
            }
        } else if let Some(value) = line.strip_prefix("Comment=") {
            comment = value.to_owned();
        } else if let Some(value) = line.strip_prefix("Exec=") {
            exec = value.to_owned();
        } else if line.eq_ignore_ascii_case("Hidden=true") {
            hidden = true;
        } else if line.eq_ignore_ascii_case("X-GNOME-Autostart-enabled=false") {
            explicitly_disabled = true;
        }
    }
    saw_entry.then_some(DesktopEntry {
        name: if name.is_empty() {
            "(unnamed)".to_owned()
        } else {
            name
        },
        comment,
        exec,
        enabled: !hidden && !explicitly_disabled,
    })
}

fn list() -> Result<i32> {
    let entries = desktop_entries()?;
    println!("Desktop autostart entries:");
    if entries.is_empty() {
        println!("  (none found)");
    }
    for (id, (path, entry)) in entries {
        let state = if entry.enabled { "enabled" } else { "disabled" };
        let source = if path.starts_with(user_autostart_dir()) {
            "user"
        } else {
            "system"
        };
        println!(
            "  {id:<40} {state:<8} {source:<6} {}",
            crate::util::terminal_safe(&entry.name)
        );
        if !entry.comment.is_empty() {
            println!(
                "    Description: {}",
                crate::util::terminal_safe(&entry.comment)
            );
        }
        if !entry.exec.is_empty() {
            println!("    Exec: {}", crate::util::terminal_safe(&entry.exec));
        }
    }

    println!("\nSystemd user services:");
    match Command::new("systemctl")
        .args([
            "--user",
            "list-unit-files",
            "--type=service",
            "--no-legend",
            "--no-pager",
        ])
        .output()
    {
        Ok(output) if output.status.success() => {
            let text = String::from_utf8_lossy(&output.stdout);
            let mut found = false;
            for line in text.lines() {
                let mut fields = line.split_whitespace();
                let Some(unit) = fields.next() else { continue };
                if !valid_user_unit(unit) {
                    continue;
                }
                let state = fields.next().unwrap_or("unknown");
                println!("  {unit:<40} {}", crate::util::terminal_safe(state));
                found = true;
            }
            if !found {
                println!("  (none found)");
            }
        }
        Ok(output) => println!("  unavailable (systemctl --user exited {})", output.status),
        Err(_) => println!("  unavailable (systemctl not found or user bus is not running)"),
    }
    Ok(0)
}

fn set_desktop_enabled(id: &str, enabled: bool) -> Result<()> {
    if !valid_desktop_id(id) {
        bail!("invalid desktop ID; use a filename such as org.example.App.desktop");
    }
    let user_file = user_autostart_dir().join(id);
    let state = state_dir();
    let marker = state.join(format!("{id}.managed"));
    let backup = state.join(format!("{id}.original"));

    if enabled {
        if !marker.is_file() {
            if desktop_entries()?
                .get(id)
                .is_some_and(|(_, entry)| entry.enabled)
            {
                println!("Already enabled: {id}");
                return Ok(());
            }
            bail!("{id} is not disabled by Werlist99; refusing to overwrite a manual setting");
        }
        enable_entry_for_paths(&user_file, &marker, &backup)?;
        println!("Enabled: {id}");
        return Ok(());
    }

    if marker.exists() {
        println!("Already disabled by Werlist99: {id}");
        return Ok(());
    }
    let entry_exists = desktop_entries()?.contains_key(id);
    disable_entry_for_paths(id, &user_file, &marker, &backup, entry_exists)?;
    println!("Disabled for this user: {id}");
    Ok(())
}

const DISABLED_OVERLAY: &[u8] = b"[Desktop Entry]\nName=Disabled by Werlist99\nHidden=true\n";

fn disable_entry_for_paths(
    id: &str,
    user_file: &Path,
    marker: &Path,
    backup: &Path,
    entry_exists: bool,
) -> Result<()> {
    if !valid_desktop_id(id) {
        bail!("invalid desktop ID");
    }
    if !entry_exists {
        bail!("autostart entry not found: {id}");
    }
    if marker.exists() {
        return Ok(());
    }
    if user_file.exists() {
        let metadata = fs::symlink_metadata(user_file)
            .with_context(|| format!("checking {}", user_file.display()))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            bail!(
                "refusing to change a non-regular user autostart entry: {}",
                user_file.display()
            );
        }
        if backup.exists() {
            bail!(
                "stale saved entry exists at {}; inspect it before retrying",
                backup.display()
            );
        }
    }
    let state_dir = marker
        .parent()
        .context("manager state path has no parent")?;
    create_private_dir_all(state_dir)
        .with_context(|| format!("creating private state directory {}", state_dir.display()))?;
    let mode = if user_file.exists() {
        let original = fs::read(user_file)
            .with_context(|| format!("reading original entry {}", user_file.display()))?;
        atomic_write(backup, &original)
            .with_context(|| format!("saving original entry {}", backup.display()))?;
        "backup\n"
    } else {
        "overlay\n"
    };
    if let Err(error) = atomic_write(user_file, DISABLED_OVERLAY) {
        let _ = fs::remove_file(backup);
        return Err(error);
    }
    if let Err(error) = atomic_write(marker, mode.as_bytes()) {
        if mode == "backup\n" {
            if let Ok(original) = fs::read(backup) {
                let _ = atomic_write(user_file, &original);
            }
        } else {
            let _ = fs::remove_file(user_file);
        }
        let _ = fs::remove_file(backup);
        return Err(error);
    }
    Ok(())
}

fn enable_entry_for_paths(user_file: &Path, marker: &Path, backup: &Path) -> Result<()> {
    let mode = fs::read_to_string(marker)
        .with_context(|| format!("reading manager state {}", marker.display()))?;
    let current = fs::read(user_file)
        .with_context(|| format!("reading Werlist99 override {}", user_file.display()))?;
    if current != DISABLED_OVERLAY {
        bail!(
            "{} changed after Werlist99 disabled it; refusing to overwrite those changes",
            user_file.display()
        );
    }
    if mode.trim() == "backup" {
        let contents = fs::read(backup)
            .with_context(|| format!("reading saved entry {}", backup.display()))?;
        atomic_write(user_file, &contents)?;
        fs::remove_file(backup)
            .with_context(|| format!("removing saved entry {}", backup.display()))?;
    } else if mode.trim() == "overlay" {
        fs::remove_file(user_file)
            .with_context(|| format!("removing Werlist99 override {}", user_file.display()))?;
    } else {
        bail!(
            "unrecognized autostart manager state in {}",
            marker.display()
        );
    }
    fs::remove_file(marker)
        .with_context(|| format!("removing manager state {}", marker.display()))?;
    Ok(())
}

fn create_private_dir_all(path: &Path) -> std::io::Result<()> {
    fs::create_dir_all(path)?;
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "private state path is not a real directory",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn atomic_write(path: &Path, contents: &[u8]) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            bail!("refusing to replace non-regular file {}", path.display());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error).with_context(|| format!("checking {}", path.display())),
    }
    let parent = path
        .parent()
        .context("target path has no parent directory")?;
    fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    for _ in 0..20 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(".werlist99-{}-{sequence}.tmp", std::process::id()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&temporary) {
            Ok(mut file) => {
                let result = (|| -> Result<()> {
                    file.write_all(contents)?;
                    file.sync_all()?;
                    fs::rename(&temporary, path)
                        .with_context(|| format!("replacing {}", path.display()))?;
                    Ok(())
                })();
                if result.is_err() {
                    let _ = fs::remove_file(&temporary);
                }
                return result;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(error).with_context(|| format!("creating {}", temporary.display()))
            }
        }
    }
    bail!(
        "could not create a temporary file beside {}",
        path.display()
    )
}

fn set_user_service_enabled(unit: &str, enabled: bool) -> Result<()> {
    if !valid_user_unit(unit) {
        bail!("invalid user service name; expected a simple name ending in .service");
    }
    let action = if enabled { "enable" } else { "disable" };
    let output = Command::new("systemctl")
        .args(["--user", action, unit])
        .output()
        .with_context(|| {
            "running systemctl --user; check that the user systemd session is active"
        })?;
    if !output.status.success() {
        bail!(
            "systemctl --user {action} {unit} failed: {}",
            crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
        );
    }
    println!(
        "{} user service {unit} (currently running services are not stopped)",
        if enabled { "Enabled" } else { "Disabled" }
    );
    Ok(())
}

fn valid_desktop_id(id: &str) -> bool {
    id.len() <= 255
        && id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && id.ends_with(".desktop")
        && id != ".desktop"
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte))
}

fn valid_user_unit(unit: &str) -> bool {
    unit.len() <= 200
        && unit
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && unit.ends_with(".service")
        && unit != ".service"
        && unit
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_.@-".contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "werlist99-autostart-{}-{stamp}",
            std::process::id()
        ))
    }

    #[test]
    fn parses_enabled_and_hidden_desktop_entries() {
        let active = parse_desktop_entry("[Desktop Entry]\nName=Example\nExec=example\n").unwrap();
        assert!(active.enabled);
        assert_eq!(active.name, "Example");
        let hidden = parse_desktop_entry("[Desktop Entry]\nName=Example\nHidden=true\n").unwrap();
        assert!(!hidden.enabled);
    }

    #[test]
    fn validates_ids_and_user_units_without_paths() {
        assert!(valid_desktop_id("org.example.App.desktop"));
        assert!(!valid_desktop_id("../evil.desktop"));
        assert!(!valid_desktop_id("-danger.desktop"));
        assert!(valid_user_unit("backup@home.service"));
        assert!(!valid_user_unit("../../evil.service"));
    }

    #[test]
    fn disable_and_enable_restores_original_user_entry() {
        let root = temp_dir();
        let user_dir = root.join("config/autostart");
        let system_dir = root.join("etc/xdg/autostart");
        let state_dir = root.join("state");
        fs::create_dir_all(&user_dir).unwrap();
        fs::create_dir_all(&system_dir).unwrap();
        let id = "org.example.App.desktop";
        let user_file = user_dir.join(id);
        let original = "[Desktop Entry]\nName=Example\nExec=example --safe\n";
        fs::write(&user_file, original).unwrap();
        let state = state_dir.join(format!("{id}.managed"));
        let backup = state_dir.join(format!("{id}.original"));
        disable_entry_for_paths(id, &user_file, &state, &backup, true).unwrap();
        assert_eq!(fs::read(&user_file).unwrap(), DISABLED_OVERLAY);
        enable_entry_for_paths(&user_file, &state, &backup).unwrap();
        assert_eq!(fs::read_to_string(&user_file).unwrap(), original);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn disabling_system_entry_creates_removable_user_override() {
        let root = temp_dir();
        let user_file = root.join("config/autostart/org.example.System.desktop");
        let marker = root.join("state/org.example.System.desktop.managed");
        let backup = root.join("state/org.example.System.desktop.original");
        disable_entry_for_paths(
            "org.example.System.desktop",
            &user_file,
            &marker,
            &backup,
            true,
        )
        .unwrap();
        assert_eq!(fs::read(&user_file).unwrap(), DISABLED_OVERLAY);
        enable_entry_for_paths(&user_file, &marker, &backup).unwrap();
        assert!(!user_file.exists());
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn atomic_writer_refuses_to_replace_symlink_targets() {
        use std::os::unix::fs::symlink;
        let root = temp_dir();
        fs::create_dir_all(&root).unwrap();
        let target = root.join("target");
        let link = root.join("link");
        fs::write(&target, b"original").unwrap();
        symlink(&target, &link).unwrap();
        assert!(atomic_write(&link, b"changed").is_err());
        assert_eq!(fs::read(&target).unwrap(), b"original");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_empty_or_unparseable_desktop_files() {
        assert!(parse_desktop_entry("[Desktop Action new]\nName=Example\n").is_none());
        let path = temp_dir();
        assert!(atomic_write(&path, b"data").is_ok());
        assert_eq!(fs::read(&path).unwrap(), b"data");
        let _ = fs::remove_file(path);
    }
}
