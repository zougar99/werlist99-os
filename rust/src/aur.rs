use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn config_path() -> PathBuf {
    std::env::var_os("WERLIST99_AUR_CONF")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/etc/werlist99/aur.conf"))
}

fn helper() -> Option<&'static str> {
    if crate::util::command_exists("yay") {
        Some("yay")
    } else if crate::util::command_exists("paru") {
        Some("paru")
    } else {
        None
    }
}

pub fn run(args: &[String]) -> Result<i32> {
    let Some(command) = args.first().map(String::as_str) else {
        usage();
        return Ok(1);
    };
    match command {
        "setup" => setup()?,
        "list" => list(),
        "search" => {
            let Some(query) = args.get(1) else {
                bail!("usage: werlist99-aur search <query>");
            };
            search(query)?;
        }
        "info" => {
            let Some(package) = args.get(1) else {
                bail!("usage: werlist99-aur info <pkg>");
            };
            info(package)?;
        }
        "install" => {
            let package = require_package(args, "install")?;
            let helper =
                helper().context("!! no AUR helper installed (run: werlist99 aur setup)")?;
            run_inherit(helper, &["-S", "--noconfirm", package])?;
        }
        "remove" => {
            let package = require_package(args, "remove")?;
            run_inherit("sudo", &["pacman", "-Rns", "--noconfirm", package])?;
        }
        "help" | "--help" | "-h" => usage(),
        _ => usage(),
    }
    Ok(0)
}

fn usage() {
    println!(
        "werlist99-aur - curated Arch User Repository layer\n\
         Usage:\n\
         werlist99-aur setup                install an AUR helper (yay preferred)\n\
         werlist99-aur list                 curated AUR packages\n\
         werlist99-aur search <query>       search the AUR\n\
         werlist99-aur info <pkg>           AUR package info\n\
         werlist99-aur install <pkg>        install (helper required)\n\
         werlist99-aur remove <pkg>         remove"
    );
}

fn list() {
    println!("Curated AUR packages ({}):", config_path().display());
    let content = fs::read_to_string(config_path()).unwrap_or_default();
    let mut found = false;
    for line in content.lines() {
        let Some((name, description)) = line.split_once('=') else {
            continue;
        };
        if valid_package_name(name) {
            println!("  {name}  —  {}", description.trim());
            found = true;
        }
    }
    if !found {
        println!("  (none)");
    }
}

fn setup() -> Result<()> {
    if let Some(existing) = helper() {
        println!("== AUR helper already installed: {existing}");
        return Ok(());
    }
    if !crate::util::command_exists("pacman") {
        bail!("!! pacman not found (not an Arch system?)");
    }
    if !crate::util::command_exists("makepkg") {
        bail!("!! makepkg not found (install base-devel)");
    }

    println!("== Building yay from the AUR (no root, makepkg)");
    let temporary = temporary_directory()?;
    let result = (|| -> Result<()> {
        let clone = Command::new("git")
            .args(["clone", "https://aur.archlinux.org/yay.git"])
            .current_dir(&temporary)
            .status()
            .context("starting git clone")?;
        if !clone.success() {
            bail!("git clone of yay failed");
        }
        let build = Command::new("makepkg")
            .args(["-si", "--noconfirm"])
            .current_dir(temporary.join("yay"))
            .status()
            .context("starting makepkg")?;
        if !build.success() {
            bail!("building yay failed");
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&temporary);
    result?;
    let installed = helper().context("AUR helper build completed but no helper was found")?;
    println!("== AUR helper ready: {installed}");
    Ok(())
}

fn temporary_directory() -> Result<PathBuf> {
    for _ in 0..100 {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("werlist99-aur-{}-{sequence}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(error).with_context(|| format!("creating {}", path.display()))
            }
        }
    }
    bail!("could not create temporary AUR build directory")
}

fn search(query: &str) -> Result<()> {
    if let Some(helper) = helper() {
        let output = Command::new(helper)
            .args(["-Ss", query])
            .stderr(Stdio::null())
            .output()
            .context("running the AUR helper")?;
        print!("{}", String::from_utf8_lossy(&output.stdout));
        return Ok(());
    }
    let url = format!(
        "https://aur.archlinux.org/rpc/v5/search/{}?by=name-desc",
        percent_encode(query)
    );
    let value = request_json(&url).context("!! AUR search needs network or an AUR helper")?;
    let results = value
        .get("results")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for result in results.iter().take(10) {
        let name = field(result, "Name");
        let version = field(result, "Version");
        let description = truncate_chars(&field(result, "Description"), 70);
        println!("aur/{name}  {version}  {description}");
    }
    Ok(())
}

fn info(package: &str) -> Result<()> {
    validate_package(package)?;
    let url = format!(
        "https://aur.archlinux.org/rpc/v5/info?arg[]={}",
        percent_encode(package)
    );
    let value = request_json(&url).with_context(|| format!("!! not found: {package}"))?;
    let results = value
        .get("results")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for result in results {
        for key in [
            "Name",
            "Version",
            "Description",
            "URL",
            "Maintainer",
            "LastModified",
        ] {
            println!("{key:<14}: {}", field(&result, key));
        }
    }
    Ok(())
}

fn request_json(url: &str) -> Result<Value> {
    if !crate::util::command_exists("curl") {
        bail!("curl is required for AUR network requests");
    }
    let output = Command::new("curl")
        .args(["-fsS", "--max-time", "20", url])
        .stderr(Stdio::null())
        .output()
        .context("starting curl")?;
    if !output.status.success() {
        bail!("network request failed");
    }
    serde_json::from_slice(&output.stdout).context("AUR returned invalid JSON")
}

fn field(object: &Value, key: &str) -> String {
    object
        .get(key)
        .map(|value| match value {
            Value::String(text) => text.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        })
        .unwrap_or_default()
}

fn truncate_chars(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        return value.to_owned();
    }
    value.chars().take(max).collect()
}

fn percent_encode(value: &str) -> String {
    let mut output = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            output.push(byte as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

fn require_package<'a>(args: &'a [String], command: &str) -> Result<&'a str> {
    let package = args
        .get(1)
        .map(String::as_str)
        .with_context(|| format!("usage: werlist99-aur {command} <pkg>"))?;
    validate_package(package)?;
    Ok(package)
}

fn validate_package(package: &str) -> Result<()> {
    if !valid_package_name(package) || !package.as_bytes()[0].is_ascii_alphanumeric() {
        bail!("invalid AUR package name: {package}");
    }
    Ok(())
}

fn valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"@._+-".contains(&byte))
}

fn run_inherit(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("starting {program}"))?;
    if !status.success() {
        bail!(
            "{program} exited with status {}",
            status.code().unwrap_or(1)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_is_encoded_as_a_single_url_component() {
        assert_eq!(
            percent_encode("my app/with spaces"),
            "my%20app%2Fwith%20spaces"
        );
    }

    #[test]
    fn package_names_cannot_be_used_as_options() {
        assert!(valid_package_name("yay").then_some(()).is_some());
        assert!(validate_package("--help").is_err());
        assert!(validate_package("bad name").is_err());
    }
}
