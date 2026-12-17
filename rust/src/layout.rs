use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const VALID: &[&str] = &["hybrid", "windows11", "macos", "minimal", "gaming"];

fn layouts_path() -> PathBuf {
    std::env::var_os("WERLIST99_LAYOUTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/etc/werlist99/layouts.json"))
}

fn state_path() -> PathBuf {
    crate::util::xdg_config_home()
        .join("werlist99")
        .join("layout.current")
}

fn waybar_dir() -> PathBuf {
    crate::util::xdg_config_home().join("waybar")
}

fn layouts(path: &Path) -> Result<Map<String, Value>> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("reading layout catalog {}", path.display()))?;
    let root: Value = serde_json::from_str(&text)
        .with_context(|| format!("parsing layout catalog {}", path.display()))?;
    root.get("layouts")
        .and_then(Value::as_object)
        .cloned()
        .context("layout catalog is missing its layouts object")
}

fn active_layout(catalog: &Map<String, Value>) -> String {
    let Some(current) = crate::util::read_trimmed(&state_path()) else {
        return "hybrid".to_owned();
    };
    if current == "nova" || !catalog.contains_key(&current) {
        "hybrid".to_owned()
    } else {
        current
    }
}

pub fn run(args: &[String]) -> Result<i32> {
    let Some(command) = args.first().map(String::as_str) else {
        usage();
        return Ok(0);
    };
    match command {
        "help" | "--help" | "-h" => usage(),
        "list" => list()?,
        "get" | "current" => current()?,
        "set" => {
            let name = args.get(1).map(String::as_str).unwrap_or("");
            set(name)?;
        }
        _ => usage(),
    }
    Ok(0)
}

fn usage() {
    println!(
        "werlist99-layout - switch desktop layout presets\n\
         Usage: werlist99-layout set|list|get [hybrid|windows11|macos|minimal|gaming]"
    );
}

fn list() -> Result<()> {
    let catalog = layouts(&layouts_path())?;
    let active = active_layout(&catalog);
    for (key, value) in catalog {
        let name = value.get("name").and_then(Value::as_str).unwrap_or("");
        let marker = if key == active { " *" } else { "" };
        println!("{key:12} {name}{marker}");
    }
    Ok(())
}

fn current() -> Result<()> {
    let catalog = layouts(&layouts_path())?;
    println!("{}", active_layout(&catalog));
    Ok(())
}

fn set(name: &str) -> Result<()> {
    if !VALID.contains(&name) {
        bail!("Unknown layout: {name}\nValid: {}", VALID.join(" "));
    }
    let catalog = layouts(&layouts_path())?;
    if !catalog.contains_key(name) {
        bail!(
            "layout '{name}' is not present in {}",
            layouts_path().display()
        );
    }

    let state = state_path();
    let parent = state.parent().context("layout state path has no parent")?;
    fs::create_dir_all(parent)
        .with_context(|| format!("creating layout state directory {}", parent.display()))?;
    fs::write(&state, format!("{name}\n"))
        .with_context(|| format!("writing layout state {}", state.display()))?;

    if let Some(theme) = find_theme(name) {
        let config = theme.join("config");
        let destination = waybar_dir();
        fs::create_dir_all(&destination).with_context(|| {
            format!("creating Waybar config directory {}", destination.display())
        })?;
        fs::copy(&config, destination.join("config"))
            .with_context(|| format!("copying {}", config.display()))?;
        let style = theme.join("style.css");
        if style.is_file() {
            fs::copy(&style, destination.join("style.css"))
                .with_context(|| format!("copying {}", style.display()))?;
        }
        reload_waybar();
        println!("Layout set: {name} (theme: {})", theme.display());
        return Ok(());
    }

    eprintln!("!! WARNING: no full theme found for '{name}' - falling back to a");
    eprintln!("!! generated waybar config (module lists only; widgets/dock/media");
    eprintln!("!! are NOT included). Prefer a full theme dir under");
    eprintln!("!! /usr/share/werlist99/layouts/{name}/waybar/ (see configs/layouts/).");
    let directory = waybar_dir();
    if crate::util::command_exists("waybar") && directory.is_dir() {
        generate_waybar_config(&catalog[name], &directory)?;
        reload_waybar();
    }
    println!("Layout set: {name}");
    Ok(())
}

fn find_theme(name: &str) -> Option<PathBuf> {
    let mut directories = Vec::new();
    if let Some(path) = std::env::var_os("WERLIST99_LAYOUTS_DIR") {
        directories.push(PathBuf::from(path));
    }
    directories.push(PathBuf::from("/usr/share/werlist99/layouts"));
    directories.push(PathBuf::from("/etc/werlist99/layouts"));
    let mut seen = BTreeSet::new();
    directories
        .into_iter()
        .filter(|path| seen.insert(path.clone()))
        .map(|path| path.join(name).join("waybar"))
        .find(|path| path.join("config").is_file())
}

fn generate_waybar_config(layout: &Value, directory: &Path) -> Result<()> {
    let empty = Value::Null;
    let top = layout.get("top_bar").unwrap_or(&empty);
    let bottom = layout.get("bottom_bar").unwrap_or(&empty);
    let bar = if top.get("enabled").and_then(Value::as_bool).unwrap_or(false) {
        top
    } else {
        bottom
    };
    let modules = |side: &str| -> Vec<String> {
        let key = format!("modules_{side}");
        bar.get(key.as_str())
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let config = json!({
        "layer": "top",
        "position": bar.get("position").and_then(Value::as_str).unwrap_or("top"),
        "height": bar.get("height").and_then(Value::as_i64).unwrap_or(32),
        "spacing": 8,
        "modules-left": modules("left"),
        "modules-center": modules("center"),
        "modules-right": modules("right"),
    });
    fs::create_dir_all(directory).with_context(|| format!("creating {}", directory.display()))?;
    let mut text = serde_json::to_vec_pretty(&config)?;
    text.push(b'\n');
    fs::write(directory.join("config"), text)
        .with_context(|| format!("writing {}", directory.join("config").display()))
}

fn reload_waybar() {
    if crate::util::command_exists("waybar") {
        let _ = Command::new("pkill").args(["-SIGUSR2", "waybar"]).status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waybar_fallback_uses_enabled_bar_and_module_sides() {
        let layout = json!({
            "top_bar": {"enabled": true, "height": 28, "modules_left": ["menu"], "modules_right": ["clock"]},
            "bottom_bar": {"enabled": false}
        });
        let path =
            std::env::temp_dir().join(format!("werlist99-layout-test-{}", std::process::id()));
        generate_waybar_config(&layout, &path).unwrap();
        let generated: Value =
            serde_json::from_slice(&fs::read(path.join("config")).unwrap()).unwrap();
        assert_eq!(generated["height"], 28);
        assert_eq!(generated["modules-left"][0], "menu");
        assert_eq!(generated["modules-right"][0], "clock");
        let _ = fs::remove_dir_all(path);
    }
}
