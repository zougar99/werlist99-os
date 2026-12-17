use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);
const BEGIN_MARKER: &str = "# BEGIN WERLIST99 SESSION RESTORE";
const END_MARKER: &str = "# END WERLIST99 SESSION RESTORE";

pub fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str).unwrap_or("help") {
        "available" => list_available(),
        "list" | "status" => list_selected(),
        "add" => {
            let id = args
                .get(1)
                .context("usage: werlist99 session add <application.desktop>")?;
            add_application(id)?;
            Ok(0)
        }
        "remove" => {
            let id = args
                .get(1)
                .context("usage: werlist99 session remove <application.desktop>")?;
            remove_application(id)?;
            Ok(0)
        }
        "enable" => {
            set_enabled(true)?;
            Ok(0)
        }
        "disable" => {
            set_enabled(false)?;
            Ok(0)
        }
        "restore" => restore(),
        "help" | "--help" | "-h" => {
            usage();
            Ok(0)
        }
        other => bail!("unknown session action: {other}; run werlist99 session help"),
    }
}

fn usage() {
    println!(
        "Werlist99 opt-in app session restore\n\
         Usage:\n\
         werlist99 session available\n\
         werlist99 session add <application.desktop>\n\
         werlist99 session remove <application.desktop>\n\
         werlist99 session list|status\n\
         werlist99 session enable|disable\n\
         werlist99 session restore\n\
         Only apps you explicitly select are stored; window titles and document paths are not recorded."
    );
}

fn data_dirs() -> Vec<PathBuf> {
    let user = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::util::home_dir().join(".local/share"));
    let system = std::env::var_os("XDG_DATA_DIRS")
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    std::iter::once(user.join("applications"))
        .chain(
            system
                .split(':')
                .filter(|path| !path.is_empty())
                .map(|path| PathBuf::from(path).join("applications")),
        )
        .collect()
}

fn state_home() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::util::home_dir().join(".local/state"))
}

fn selected_file() -> PathBuf {
    state_home().join("werlist99/session-apps")
}

fn labwc_autostart() -> PathBuf {
    crate::util::xdg_config_home().join("labwc/autostart")
}

fn desktop_name(contents: &str) -> Option<String> {
    let mut in_entry = false;
    let mut name = None;
    let mut hidden = false;
    for raw in contents.lines() {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry || line.starts_with('#') {
            continue;
        }
        if let Some(value) = line.strip_prefix("Name=") {
            if name.is_none() {
                name = Some(value.to_owned());
            }
        }
        if line.eq_ignore_ascii_case("Hidden=true") || line.eq_ignore_ascii_case("NoDisplay=true") {
            hidden = true;
        }
    }
    (!hidden).then_some(name).flatten()
}

fn available_apps() -> BTreeMap<String, (String, PathBuf)> {
    available_apps_from(data_dirs())
}

fn available_apps_from(
    directories: impl IntoIterator<Item = PathBuf>,
) -> BTreeMap<String, (String, PathBuf)> {
    let mut apps = BTreeMap::new();
    let mut shadowed = BTreeSet::new();
    for directory in directories {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for item in entries.flatten() {
            let path = item.path();
            let Some(id) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !valid_app_id(id) || !path.is_file() || !shadowed.insert(id.to_owned()) {
                continue;
            }
            if let Ok(contents) = fs::read_to_string(&path) {
                if let Some(name) = desktop_name(&contents) {
                    apps.insert(id.to_owned(), (name, path));
                }
            }
        }
    }
    apps
}

fn list_available() -> Result<i32> {
    let apps = available_apps();
    if apps.is_empty() {
        println!("No visible desktop applications were found in the XDG application directories.");
    } else {
        println!("Available applications (use the desktop ID shown on the left):");
        for (id, (name, _)) in apps {
            println!("  {id:<44} {}", crate::util::terminal_safe(&name));
        }
    }
    Ok(0)
}

fn load_selected() -> Result<Vec<String>> {
    Ok(read_optional(&selected_file())?
        .lines()
        .map(str::trim)
        .filter(|id| valid_app_id(id))
        .map(str::to_owned)
        .collect())
}

fn read_optional(path: &Path) -> Result<String> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(contents),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
    }
}

fn write_selected(apps: &[String]) -> Result<()> {
    let path = selected_file();
    let parent = path
        .parent()
        .context("session list has no parent directory")?;
    fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    let mut contents = apps.join("\n");
    if !contents.is_empty() {
        contents.push('\n');
    }
    atomic_write(&path, contents.as_bytes())
}

fn add_application(id: &str) -> Result<()> {
    if !valid_app_id(id) {
        bail!("use a simple .desktop ID, not a path");
    }
    if !available_apps().contains_key(id) {
        bail!("application not found in XDG application directories: {id}");
    }
    let mut apps = load_selected()?;
    if !apps.iter().any(|existing| existing == id) {
        apps.push(id.to_owned());
    }
    apps.sort();
    write_selected(&apps)?;
    println!("Selected for next login: {id}");
    println!("Run `werlist99 session enable` to opt in to restoring this app in labwc.");
    Ok(())
}

fn remove_application(id: &str) -> Result<()> {
    if !valid_app_id(id) {
        bail!("use a simple .desktop ID, not a path");
    }
    let mut apps = load_selected()?;
    let old_len = apps.len();
    apps.retain(|existing| existing != id);
    if apps.len() == old_len {
        bail!("application was not selected: {id}");
    }
    write_selected(&apps)?;
    println!("Removed from session restore: {id}");
    Ok(())
}

fn list_selected() -> Result<i32> {
    let apps = load_selected()?;
    if apps.is_empty() {
        println!("No applications selected for session restore.");
    } else {
        println!("Selected apps (desktop IDs only):");
        for id in apps {
            println!("  {id}");
        }
    }
    let autostart = read_optional(&labwc_autostart())?;
    let has_begin = autostart.contains(BEGIN_MARKER);
    let has_end = autostart.contains(END_MARKER);
    let restore_state = match (has_begin, has_end) {
        (false, false) => "disabled",
        (true, true) if remove_marked_block(&autostart).is_ok() => "enabled",
        _ => "needs manual repair",
    };
    println!("Login restore: {restore_state}");
    Ok(0)
}

fn set_enabled(enabled: bool) -> Result<()> {
    let path = labwc_autostart();
    let existing = read_optional(&path)?;
    let has_begin = existing.contains(BEGIN_MARKER);
    let has_end = existing.contains(END_MARKER);
    if has_begin != has_end {
        bail!(
            "labwc autostart has an incomplete Werlist99 restore block; edit {} manually",
            path.display()
        );
    }
    if has_begin {
        remove_marked_block(&existing)?;
    }
    if enabled && has_begin {
        println!("Session restore is already enabled.");
        return Ok(());
    }
    if !enabled && !has_begin {
        println!("Session restore is already disabled.");
        return Ok(());
    }
    let updated = if enabled {
        let mut content = existing;
        if !content.is_empty() && !content.ends_with('\n') {
            content.push('\n');
        }
        content.push_str(&format!(
            "{BEGIN_MARKER}\nwerlist99-session restore &\n{END_MARKER}\n"
        ));
        content
    } else {
        remove_marked_block(&existing)?
    };
    atomic_write_with_mode(&path, updated.as_bytes(), 0o700)?;
    println!(
        "Session restore {} for future labwc logins.",
        if enabled { "enabled" } else { "disabled" }
    );
    Ok(())
}

fn remove_marked_block(contents: &str) -> Result<String> {
    let mut output = Vec::new();
    let mut block = Vec::new();
    let mut inside = false;
    let mut found = false;
    for line in contents.lines() {
        if line == BEGIN_MARKER {
            if inside || found {
                bail!("duplicate session restore markers");
            }
            inside = true;
            found = true;
            block.clear();
            continue;
        }
        if line == END_MARKER {
            if !inside {
                bail!("session restore end marker has no matching start");
            }
            if block.len() != 1 || block[0] != "werlist99-session restore &" {
                bail!("managed session restore block was modified; refusing to remove it");
            }
            inside = false;
            continue;
        }
        if inside {
            block.push(line);
        } else {
            output.push(line);
        }
    }
    if inside {
        bail!("session restore block is incomplete");
    }
    if !found {
        bail!("session restore block not found");
    }
    let mut result = output.join("\n");
    if contents.ends_with('\n') && !result.is_empty() {
        result.push('\n');
    }
    Ok(result)
}

fn restore() -> Result<i32> {
    let apps = load_selected()?;
    if apps.is_empty() {
        println!("No apps selected; session restore did nothing.");
        return Ok(0);
    }
    if !crate::util::command_exists("gtk-launch") {
        bail!(
            "gtk-launch is unavailable; install the GTK desktop runtime to restore selected apps"
        );
    }
    // labwc runs its autostart script early; give portals and the user bus a moment to settle.
    thread::sleep(Duration::from_secs(2));
    let available = available_apps();
    let mut launched = 0;
    for id in apps {
        if !available.contains_key(&id) {
            eprintln!("Skipping missing application: {id}");
            continue;
        }
        let launch_id = id.strip_suffix(".desktop").unwrap_or(&id);
        match Command::new("gtk-launch").arg(launch_id).spawn() {
            Ok(_child) => {
                println!("Started {id}");
                launched += 1;
                thread::sleep(Duration::from_millis(400));
            }
            Err(error) => eprintln!("Could not start {id}: {error}"),
        }
    }
    println!(
        "Started {launched} selected application(s); no window or document history was restored."
    );
    Ok(0)
}

fn atomic_write(path: &Path, contents: &[u8]) -> Result<()> {
    atomic_write_with_mode(path, contents, 0o600)
}

fn atomic_write_with_mode(path: &Path, contents: &[u8], mode: u32) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
            bail!("refusing to replace non-regular file {}", path.display());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error).with_context(|| format!("checking {}", path.display())),
    }
    let parent = path.parent().context("target file has no parent")?;
    fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    for _ in 0..20 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(
            ".werlist99-session-{}-{sequence}.tmp",
            std::process::id()
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(mode);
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

fn valid_app_id(id: &str) -> bool {
    id.len() <= 255
        && id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && id.ends_with(".desktop")
        && id != ".desktop"
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte))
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
        std::env::temp_dir().join(format!("werlist99-session-{}-{stamp}", std::process::id()))
    }

    #[test]
    fn validates_desktop_ids_and_hides_invisible_apps() {
        assert!(valid_app_id("org.example.Writer.desktop"));
        assert!(!valid_app_id("../bad.desktop"));
        assert!(!valid_app_id("-danger.desktop"));
        assert_eq!(
            desktop_name("[Desktop Entry]\nName=Writer\nExec=writer\n").as_deref(),
            Some("Writer")
        );
        assert!(desktop_name("[Desktop Entry]\nName=Hidden\nNoDisplay=true\n").is_none());
    }

    #[test]
    fn user_hidden_desktop_entry_shadows_system_application() {
        let root = temp_dir();
        let user = root.join("user/applications");
        let system = root.join("system/applications");
        fs::create_dir_all(&user).unwrap();
        fs::create_dir_all(&system).unwrap();
        let id = "org.example.Hidden.desktop";
        fs::write(
            user.join(id),
            "[Desktop Entry]\nName=Hidden override\nHidden=true\n",
        )
        .unwrap();
        fs::write(
            system.join(id),
            "[Desktop Entry]\nName=Visible system copy\nExec=example\n",
        )
        .unwrap();
        let apps = available_apps_from([user, system]);
        assert!(!apps.contains_key(id));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn removes_only_the_managed_labwc_block() {
        let contents = "first\n# BEGIN WERLIST99 SESSION RESTORE\nwerlist99-session restore &\n# END WERLIST99 SESSION RESTORE\nlast\n";
        assert_eq!(remove_marked_block(contents).unwrap(), "first\nlast\n");
        assert!(remove_marked_block("# END WERLIST99 SESSION RESTORE\n").is_err());
        assert!(remove_marked_block("# BEGIN WERLIST99 SESSION RESTORE\ncustom-command &\n# END WERLIST99 SESSION RESTORE\n").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn atomic_session_writer_refuses_to_replace_symlinks() {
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
    fn detects_partial_or_duplicate_markers() {
        assert!(remove_marked_block("# BEGIN WERLIST99 SESSION RESTORE\n").is_err());
        assert!(remove_marked_block("# BEGIN WERLIST99 SESSION RESTORE\n# BEGIN WERLIST99 SESSION RESTORE\n# END WERLIST99 SESSION RESTORE\n").is_err());
    }
}
