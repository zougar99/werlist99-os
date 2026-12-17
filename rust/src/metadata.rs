use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::Path;
use std::process::Command;

pub fn run(args: &[String]) -> Result<i32> {
    if args.len() != 3 {
        bail!("usage: werlist99-tools metadata <directory> <build-number> <git-ref>");
    }
    let directory = Path::new(&args[0]);
    let build = args[1]
        .parse::<u64>()
        .context("build number must be an integer")?;
    let reference = &args[2];
    let mut versions = Map::new();

    for entry in
        fs::read_dir(directory).with_context(|| format!("reading {}", directory.display()))?
    {
        let path = entry?.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("deb") {
            continue;
        }
        let filename = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let package = filename.split('_').next().unwrap_or_default();
        if package.is_empty() {
            continue;
        }
        let output = Command::new("dpkg-deb")
            .args(["-f"])
            .arg(&path)
            .arg("Version")
            .output()
            .with_context(|| format!("reading package metadata from {}", path.display()))?;
        if !output.status.success() {
            bail!("dpkg-deb failed for {}", path.display());
        }
        let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        versions.insert(package.to_owned(), Value::String(version));
    }

    let metadata = json!({
        "build": build,
        "ref": reference,
        "versions": versions,
    });
    let output_path = directory.join("metadata.json");
    let mut output = serde_json::to_vec_pretty(&metadata)?;
    output.push(b'\n');
    fs::write(&output_path, output)
        .with_context(|| format!("writing {}", output_path.display()))?;
    println!("{}", serde_json::to_string_pretty(&metadata)?);
    Ok(0)
}
