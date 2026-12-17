use anyhow::{bail, Context, Result};
use roxmltree::Document;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

struct Checker {
    count: usize,
}

impl Checker {
    fn new() -> Self {
        Self { count: 0 }
    }

    fn require(&mut self, condition: bool, message: impl AsRef<str>) -> Result<()> {
        if !condition {
            bail!("FAIL Settings app: {}", message.as_ref());
        }
        self.count += 1;
        Ok(())
    }
}

pub fn run_settings(args: &[String]) -> Result<i32> {
    let root = args
        .first()
        .map(PathBuf::from)
        .unwrap_or(std::env::current_dir()?);
    let count = check_settings_wiring(&root)?;
    println!("Settings/system wiring: {count} checks passed");
    Ok(0)
}

pub fn run_ci(args: &[String]) -> Result<i32> {
    let root = args
        .first()
        .map(PathBuf::from)
        .unwrap_or(std::env::current_dir()?);
    validate_layouts(&root)?;
    validate_toolbox(&root)?;
    validate_waybar(&root)?;
    validate_feature_registry(&root)?;
    validate_calamare_skeleton(&root)?;
    let count = check_settings_wiring(&root)?;
    println!("CI configuration validation passed; Settings/system wiring: {count} checks");
    Ok(0)
}

pub fn check_settings_wiring(root: &Path) -> Result<usize> {
    let mut check = Checker::new();
    let source = root.join("packages/werlist99-settings/src");
    let qrc_path = source.join("qml.qrc");
    let qrc_text =
        fs::read_to_string(&qrc_path).with_context(|| format!("reading {}", qrc_path.display()))?;
    // Qt resource files do not need this optional declaration, and roxmltree
    // deliberately rejects DTDs. Strip the legacy RCC declaration if present.
    let qrc_text = qrc_text.replace("<!DOCTYPE RCC>", "");
    let qrc_document =
        Document::parse(&qrc_text).with_context(|| format!("parsing {}", qrc_path.display()))?;
    let mut resources = HashMap::new();
    for entry in qrc_document
        .descendants()
        .filter(|node| node.has_tag_name("file"))
    {
        let relative = entry.text().unwrap_or_default().trim();
        check.require(!relative.is_empty(), "qrc has an empty file entry")?;
        check.require(
            source.join(relative).is_file(),
            format!("qrc source is missing: {relative}"),
        )?;
        let alias = entry.attribute("alias").unwrap_or(relative);
        resources.insert(alias.to_owned(), relative.to_owned());
    }
    check.require(
        resources.get("main.qml").map(String::as_str) == Some("qml/main.qml"),
        "main.qml must resolve at qrc:/qml/main.qml",
    )?;
    check.require(
        resources.contains_key("NetworkPage.qml"),
        "page resources must be aliased beside the QML entry point",
    )?;

    let main_qml_path = source.join("qml/main.qml");
    let main_qml = fs::read_to_string(&main_qml_path)
        .with_context(|| format!("reading {}", main_qml_path.display()))?;
    let main_cpp = fs::read_to_string(source.join("main.cpp"))?;
    check.require(
        main_cpp.contains("qrc:/qml/main.qml"),
        "C++ must load the resource path declared by qml.qrc",
    )?;
    check.require(
        main_qml.contains("currentIndex: 0"),
        "the category list must select a page on startup",
    )?;
    check.require(
        main_qml.contains("root.selectCategory(categoryItem.index, true)"),
        "clicking a category must select its corresponding page",
    )?;
    let expected_pages = [
        "NetworkPage",
        "SoundPage",
        "PersonalizationPage",
        "SystemPage",
        "PrivacyPage",
        "GamingPage",
        "FormatPage",
        "AppsPage",
        "AccountsPage",
        "LanguagePage",
        "AccessibilityPage",
        "UpdatePage",
        "SettingsToolsPage",
        "AboutPage",
    ];
    check.require(
        expected_pages
            .iter()
            .all(|page| resources.contains_key(&format!("{page}.qml"))),
        "every built-in Settings page must be embedded in qml.qrc",
    )?;
    check.require(
        expected_pages
            .iter()
            .all(|page| main_qml.contains(&format!("{page} {{ }}"))),
        "every built-in category must map to a QML page component",
    )?;
    check.require(
        main_qml.contains("modulePageLoader")
            && main_qml.contains("settingsModules")
            && main_qml.contains("syncModuleCategories"),
        "external Settings modules must be discovered and loaded dynamically",
    )?;
    check.require(
        main_qml.contains("LayoutMirroring.enabled")
            && main_qml.contains("categoryList")
            && main_qml.contains("navigationHistory"),
        "the Settings shell must support RTL mirroring and keyboard-friendly navigation",
    )?;

    let qml_files = collect_qml_files(&source.join("qml"))?;
    check.require(!qml_files.is_empty(), "QML files should be present")?;
    for path in qml_files {
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        check.require(
            !text.contains("Process {"),
            format!(
                "unsupported QML Process type remains in {}",
                path.strip_prefix(&source).unwrap_or(&path).display()
            ),
        )?;
    }

    let bridge = fs::read_to_string(source.join("systemactions.cpp"))?;
    check.require(
        bridge.contains("process_.setProgram(program)")
            && bridge.contains("process_.setArguments(arguments)"),
        "QML actions must execute argv directly, not through a shell",
    )?;
    check.require(
        !bridge.contains("sh -c") && !bridge.contains("system("),
        "the settings action bridge must not invoke a shell",
    )?;
    check.require(
        bridge.contains("arguments.at(1) == QLatin1StringView(\"--once\")"),
        "Settings must invoke the one-shot update check, not the desktop polling daemon",
    )?;
    check.require(
        bridge.contains("refreshSettingsModules")
            && bridge.contains("loadSettingsTools")
            && bridge.contains("settingsToolLauncher"),
        "the bridge must discover modules and expose the licensed tools catalog",
    )?;
    check.require(
        resources.contains_key("SettingsToolsPage.qml")
            && resources.contains_key("SettingsButton.qml")
            && resources.contains_key("toolbox.conf"),
        "the GUI bundle must include the tools page, themed controls and catalog fallback",
    )?;

    let package_list =
        fs::read_to_string(root.join("build/archiso/editions/werlist99-desktop.pkgs"))?;
    check.require(
        package_list
            .lines()
            .any(|line| line.trim() == "werlist99-settings"),
        "the Desktop ISO package list must install the Settings GUI",
    )?;
    let iso_build = fs::read_to_string(root.join("build/archiso/build.sh"))?;
    check.require(
        iso_build.contains("qt6-tools") && iso_build.contains("qt6-declarative"),
        "the ISO host must install Qt build tools before compiling Settings",
    )?;
    check.require(
        iso_build.contains("pacman -Syu --needed") && !iso_build.contains("pacman -Sy --needed"),
        "ISO dependency installation must not create a partial Arch upgrade",
    )?;
    let quicksettings = fs::read_to_string(root.join("scripts/werlist99-quicksettings"))?;
    check.require(
        quicksettings.contains("werlist99-settings-gui"),
        "Quick Settings must open the graphical app",
    )?;
    let settings_package = fs::read_to_string(root.join("packages/werlist99-settings/PKGBUILD"))?;
    check.require(
        settings_package.contains("install -Dm755 werlist99-settings")
            && settings_package.contains("Exec=werlist99-settings-gui"),
        "the Settings PKGBUILD must install the binary and desktop entry used by the launchers",
    )?;
    check.require(
        settings_package.contains("module-template") && settings_package.contains("optdepends=("),
        "the Settings package must ship the module starter and optional open-source tools",
    )?;
    check.require(
        root.join("scripts/werlist99-settings-module").is_file()
            && root
                .join("packages/werlist99-settings/module-template/manifest.json")
                .is_file(),
        "the QML module development helper and starter manifest must be tracked",
    )?;
    let welcome = fs::read_to_string(root.join("scripts/werlist99-welcome"))?;
    let autostart =
        fs::read_to_string(root.join("build/archiso/airootfs/etc/skel/.config/labwc/autostart"))?;
    check.require(
        welcome.contains("XDG_CONFIG_HOME") && autostart.contains("werlist99-welcome"),
        "first-run welcome must be launched from the session and store a per-user marker",
    )?;

    let branding = fs::read_to_string(root.join("scripts/werlist99-debrand"))?;
    check.require(
        branding.contains("mkinitcpio -P") && branding.contains("/etc/firefox/policies"),
        "de-branding must use Arch Linux paths and initramfs tooling",
    )?;
    check.require(
        !branding.contains("Debian 12")
            && !branding
                .lines()
                .any(|line| line.trim_start().starts_with("update-initramfs")),
        "de-branding must not retain Debian-only commands or identity",
    )?;
    let calamares = fs::read_to_string(
        root.join("build/archiso/airootfs/etc/calamares/branding/werlist99/show.qml"),
    )?;
    check.require(
        calamares.contains("built on Arch Linux") && !calamares.contains("Debian"),
        "the installer slideshow must identify the current base",
    )?;

    let bus_source = fs::read_to_string(root.join("rust/src/bus.rs"))?;
    check.require(
        bus_source.contains("#[zbus::interface(name = \"org.werlist99.Settings\")]")
            && bus_source.contains("fn get(")
            && bus_source.contains("fn set(")
            && bus_source.contains("fn get_features(")
            && bus_source.contains("fn run_cli(")
            && bus_source.contains("fn status("),
        "the Rust D-Bus service must expose the Settings methods",
    )?;

    Ok(check.count)
}

fn collect_qml_files(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if !directory.is_dir() {
        return Ok(files);
    }
    for entry in
        fs::read_dir(directory).with_context(|| format!("reading {}", directory.display()))?
    {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(collect_qml_files(&path)?);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("qml") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn validate_layouts(root: &Path) -> Result<()> {
    let path = root.join("configs/layouts.json");
    let value: Value = serde_json::from_slice(
        &fs::read(&path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    let layouts = value
        .get("layouts")
        .and_then(Value::as_object)
        .context("layouts.json is missing its layouts object")?;
    let expected: BTreeSet<&str> = ["hybrid", "windows11", "macos", "minimal", "gaming"]
        .into_iter()
        .collect();
    let actual: BTreeSet<&str> = layouts.keys().map(String::as_str).collect();
    if actual != expected {
        bail!("layouts.json has unexpected layout names: {actual:?}");
    }
    for (name, layout) in layouts {
        if layout.get("name").and_then(Value::as_str).is_none() {
            bail!("layout {name} is missing its name");
        }
    }
    println!("layouts.json OK");
    Ok(())
}

fn validate_toolbox(root: &Path) -> Result<()> {
    let path = root.join("build/archiso/airootfs/etc/werlist99/toolbox.conf");
    let content =
        fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut count = 0;
    for (index, raw_line) in content.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() != 6 {
            bail!("bad toolbox row at line {}: expected 6 fields", index + 1);
        }
        if !parts[4].starts_with("https://") {
            bail!("bad toolbox source URL for {}", parts[1]);
        }
        if parts[1].is_empty() || parts[2].is_empty() || parts[3].is_empty() || parts[5].is_empty()
        {
            bail!("empty toolbox field at line {}", index + 1);
        }
        count += 1;
    }
    if count < 90 {
        bail!("toolbox catalog too small: {count}");
    }
    println!("toolbox catalog OK ({count} tools)");
    Ok(())
}

fn validate_waybar(root: &Path) -> Result<()> {
    let path = root.join("configs/waybar/config.json");
    let _: Value = serde_json::from_slice(
        &fs::read(&path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    println!("Waybar config JSON OK");
    Ok(())
}

fn validate_feature_registry(root: &Path) -> Result<()> {
    let path = root.join("build/archiso/airootfs/etc/werlist99/features.conf");
    let content =
        fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let config_dir = root.join("build/archiso/airootfs/etc/werlist99");
    for line in content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        if let Some(file) = registry_field(line, "file:") {
            if file != "none" && !config_dir.join(file).is_file() {
                bail!("missing feature config {file}");
            }
        }
        if let Some(script) = registry_field(line, "script:") {
            if script != "none" && !root.join("scripts").join(script).is_file() {
                bail!("missing feature script scripts/{script}");
            }
        }
    }
    let defaults = root.join("build/archiso/airootfs/usr/share/werlist99/settings.defaults");
    if !defaults.is_file() {
        bail!("missing {}", defaults.display());
    }
    println!("feature registry OK");
    Ok(())
}

fn registry_field<'a>(line: &'a str, marker: &str) -> Option<&'a str> {
    let remainder = line.split_once(marker)?.1.trim_start();
    let value = remainder
        .split(|character: char| character == ',' || character == '}' || character.is_whitespace())
        .next()?;
    (!value.is_empty()).then_some(value)
}

fn validate_calamare_skeleton(root: &Path) -> Result<()> {
    let branding = fs::read_to_string(
        root.join("build/archiso/airootfs/etc/calamares/branding/werlist99/branding.desc"),
    )?;
    let settings =
        fs::read_to_string(root.join("build/archiso/airootfs/etc/calamares/settings.conf"))?;
    if !branding.contains("componentName: werlist99") || !settings.contains("branding: werlist99") {
        bail!("Calamares branding/config is inconsistent");
    }
    println!("Calamares branding OK");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_field_stops_before_delimiters() {
        assert_eq!(
            registry_field(
                "focus: { file: search.conf, script: werlist99-search }",
                "file:"
            ),
            Some("search.conf")
        );
        assert_eq!(
            registry_field("focus: { script: werlist99-search }", "script:"),
            Some("werlist99-search")
        );
        assert_eq!(
            registry_field("focus: { script: none }", "script:"),
            Some("none")
        );
    }
}
