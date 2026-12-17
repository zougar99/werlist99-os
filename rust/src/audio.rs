use anyhow::{bail, Context, Result};
use std::process::Command;

pub fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str).unwrap_or("status") {
        "status" | "list" => status(),
        "default" => {
            let id = args
                .get(1)
                .context("usage: werlist99 audio default <wpctl-node-id>")?;
            set_default(id)?;
            Ok(0)
        }
        "help" | "--help" | "-h" => {
            usage();
            Ok(0)
        }
        other => bail!("unknown audio action: {other}; run werlist99 audio help"),
    }
}

fn usage() {
    println!(
        "Werlist99 audio device profiles\n\
         Usage:\n\
         werlist99 audio status\n\
         werlist99 audio default <wpctl-node-id>\n\
         Uses PipeWire/WirePlumber and stores the default choice through wpctl."
    );
}

fn status() -> Result<i32> {
    if !crate::util::command_exists("wpctl") {
        bail!("wpctl is not available; install PipeWire and WirePlumber on the Desktop edition");
    }
    let output = Command::new("wpctl")
        .args(["status", "-n"])
        .output()
        .context("running wpctl status")?;
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        println!("{}", crate::util::terminal_safe(line));
    }
    if !output.status.success() {
        bail!(
            "wpctl could not read PipeWire devices: {}",
            crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
        );
    }
    println!("\nSet a default output or microphone with `werlist99 audio default <node-id>`. Check the node ID in the list above.");
    Ok(0)
}

fn valid_node_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 10 && id.bytes().all(|byte| byte.is_ascii_digit())
}

fn set_default(id: &str) -> Result<()> {
    if !valid_node_id(id) {
        bail!("PipeWire node ID must be a numeric ID shown by `werlist99 audio status`");
    }
    if !crate::util::command_exists("wpctl") {
        bail!("wpctl is not available; install PipeWire and WirePlumber");
    }
    let output = Command::new("wpctl")
        .args(["set-default", id])
        .output()
        .context("running wpctl set-default")?;
    if !output.status.success() {
        bail!(
            "could not set PipeWire default node {id}: {}",
            crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
        );
    }
    println!("Default audio node set to {id} for the current user session.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_numeric_pipewire_node_ids() {
        for value in ["", "../../bin/sh", "1;reboot", "-1", "12345678901"] {
            assert!(!valid_node_id(value));
        }
        assert!(valid_node_id("42"));
    }
}
