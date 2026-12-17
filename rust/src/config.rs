use anyhow::{bail, Context, Result};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub fn defaults_path() -> PathBuf {
    std::env::var_os("WERLIST99_SETTINGS_DEFAULTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/usr/share/werlist99/settings.defaults"))
}

pub fn system_path() -> PathBuf {
    std::env::var_os("WERLIST99_SETTINGS_SYSTEM")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/etc/werlist99/settings.conf"))
}

pub fn user_path() -> PathBuf {
    std::env::var_os("WERLIST99_SETTINGS_USER")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::util::home_dir().join(".config/werlist99/settings.conf"))
}

pub fn get_setting(key: &str) -> Option<String> {
    [user_path(), system_path(), defaults_path()]
        .iter()
        .find_map(|path| read_key(path, key))
}

pub fn read_key(path: &Path, key: &str) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    content.lines().find_map(|raw| {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let (name, raw_value) = line.split_once('=').or_else(|| line.split_once(':'))?;
        if name.trim() != key {
            return None;
        }
        Some(unquote(raw_value.trim()).to_owned())
    })
}

fn unquote(value: &str) -> &str {
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        if matches!(bytes[0], b'\'' | b'"') && bytes[0] == bytes[value.len() - 1] {
            return &value[1..value.len() - 1];
        }
    }
    value
}

pub fn set_user_setting(key: &str, value: &str) -> Result<()> {
    write_user_setting(&user_path(), key, value)
}

pub fn write_user_setting(path: &Path, key: &str, value: &str) -> Result<()> {
    if !valid_key(key) {
        bail!("invalid setting key");
    }
    if value.contains('\n') || value.contains('\r') {
        bail!("setting values must be a single line");
    }

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    create_private_dir_all(parent)
        .with_context(|| format!("creating settings directory {}", parent.display()))?;

    let existing = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
    };

    let mut retained = Vec::new();
    for line in existing.lines() {
        let stripped = line.trim();
        if stripped.is_empty() || stripped.starts_with('#') {
            retained.push(line.to_owned());
            continue;
        }
        let existing_key = stripped
            .split_once('=')
            .or_else(|| stripped.split_once(':'))
            .map(|(name, _)| name.trim());
        if existing_key != Some(key) {
            retained.push(line.to_owned());
        }
    }
    retained.push(format!("{key}={value}"));
    let mut output = retained.join("\n");
    output.push('\n');

    let (temporary_path, mut file) = create_temporary_file(parent)?;
    let write_result = (|| -> Result<()> {
        file.write_all(output.as_bytes())
            .with_context(|| format!("writing {}", temporary_path.display()))?;
        file.sync_all()
            .with_context(|| format!("syncing {}", temporary_path.display()))?;
        fs::rename(&temporary_path, path)
            .with_context(|| format!("replacing {}", path.display()))?;
        if let Ok(directory) = File::open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&temporary_path);
    }
    write_result
}

fn create_private_dir_all(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true).mode(0o700).create(path)
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(path)
    }
}

fn create_temporary_file(parent: &Path) -> Result<(PathBuf, File)> {
    for _ in 0..100 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(".settings-{}-{sequence}", std::process::id()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(error).with_context(|| format!("creating {}", path.display()))
            }
        }
    }
    bail!("could not allocate a temporary settings file")
}

pub fn valid_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 128
        && bytes[0].is_ascii_lowercase()
        && bytes[1..]
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"_.-".contains(byte))
}

pub fn features_path() -> PathBuf {
    std::env::var_os("WERLIST99_FEATURES_CONF")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/etc/werlist99/features.conf"))
}

pub fn features_status() -> Vec<String> {
    let Ok(content) = fs::read_to_string(features_path()) else {
        return Vec::new();
    };
    content.lines().filter_map(parse_feature_status).collect()
}

fn parse_feature_status(line: &str) -> Option<String> {
    let line = line.trim_start();
    if line.starts_with('#') {
        return None;
    }
    let (name, rest) = line.split_once(':')?;
    let name = name.trim();
    let name_bytes = name.as_bytes();
    if name_bytes.is_empty()
        || !name_bytes[0].is_ascii_lowercase()
        || !name_bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
    {
        return None;
    }
    let rest = rest.trim_start();
    let body = rest.strip_prefix('{')?.trim_start();
    let status_tail = body.strip_prefix("status:")?.trim_start();
    let status: String = status_tail
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect();
    (!status.is_empty()).then(|| format!("{name}:{status}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_path() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("werlist99-config-{}-{stamp}", std::process::id()))
    }

    #[test]
    fn reads_both_supported_key_value_forms_and_quotes() {
        let path = temporary_path();
        fs::write(&path, "# ignored\ntheme.dark: 'auto'\nlayout=hybrid\n").unwrap();
        assert_eq!(read_key(&path, "theme.dark").as_deref(), Some("auto"));
        assert_eq!(read_key(&path, "layout").as_deref(), Some("hybrid"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn setting_write_is_atomic_in_effect_and_keeps_other_lines() {
        let dir = temporary_path();
        let path = dir.join("settings.conf");
        write_user_setting(&path, "theme.dark", "true").unwrap();
        write_user_setting(&path, "theme.dark", "false").unwrap();
        let content = fs::read_to_string(&path).unwrap();
        assert_eq!(content, "theme.dark=false\n");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_invalid_key_and_multiline_value() {
        let dir = temporary_path();
        let path = dir.join("settings.conf");
        assert!(write_user_setting(&path, "Bad-Key", "value").is_err());
        assert!(write_user_setting(&path, "theme.dark", "a\nb").is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn parses_feature_registry_status_lines() {
        assert_eq!(
            parse_feature_status("focus-mode: { status: implemented, backend: x }").as_deref(),
            Some("focus-mode:implemented")
        );
        assert!(parse_feature_status("# focus-mode: { status: implemented }").is_none());
    }
}
