use anyhow::{bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
struct BlockDevice {
    name: String,
    kind: String,
    transport: String,
    removable: bool,
    label: String,
    size: String,
    mountpoints: String,
    parent: String,
}

pub fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str).unwrap_or("help") {
        "list" => list(),
        "eject" => {
            let name = args
                .get(1)
                .context("usage: werlist99 usb eject <removable-disk>")?;
            eject(name)?;
            Ok(0)
        }
        "auto-mount" => auto_mount(args.get(1).map(String::as_str).unwrap_or("status")),
        "watch" => watch(),
        "help" | "--help" | "-h" => {
            usage();
            Ok(0)
        }
        other => bail!("unknown USB action: {other}; run werlist99 usb help"),
    }
}

fn usage() {
    println!(
        "Werlist99 removable-media controls\n\
         Usage:\n\
         werlist99 usb list\n\
         werlist99 usb watch\n\
         werlist99 usb eject <disk-name>\n\
         werlist99 usb auto-mount [status|on|off]\n\
         Eject only accepts removable USB disks; unmounts use the desktop authorization service."
    );
}

fn scan_devices() -> Result<Vec<BlockDevice>> {
    let output = Command::new("lsblk")
        .args([
            "-P",
            "-o",
            "NAME,TYPE,TRAN,RM,LABEL,SIZE,MOUNTPOINTS,PKNAME",
        ])
        .output()
        .context("running lsblk to inspect removable storage")?;
    if !output.status.success() {
        bail!(
            "lsblk failed: {}",
            crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(parse_pairs)
        .map(|fields| BlockDevice {
            name: fields.get("NAME").cloned().unwrap_or_default(),
            kind: fields.get("TYPE").cloned().unwrap_or_default(),
            transport: fields.get("TRAN").cloned().unwrap_or_default(),
            removable: fields.get("RM").is_some_and(|value| value == "1"),
            label: fields.get("LABEL").cloned().unwrap_or_default(),
            size: fields.get("SIZE").cloned().unwrap_or_default(),
            mountpoints: fields.get("MOUNTPOINTS").cloned().unwrap_or_default(),
            parent: fields.get("PKNAME").cloned().unwrap_or_default(),
        })
        .collect())
}

fn parse_pairs(line: &str) -> Option<BTreeMap<String, String>> {
    let bytes = line.as_bytes();
    let mut cursor = 0;
    let mut fields = BTreeMap::new();
    while cursor < bytes.len() {
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor == bytes.len() {
            break;
        }
        let start = cursor;
        while cursor < bytes.len() && bytes[cursor] != b'=' {
            cursor += 1;
        }
        if cursor == bytes.len() {
            return None;
        }
        let key = std::str::from_utf8(&bytes[start..cursor]).ok()?.to_owned();
        cursor += 1;
        if cursor >= bytes.len() || bytes[cursor] != b'"' {
            return None;
        }
        cursor += 1;
        let mut value = Vec::new();
        let mut closed = false;
        while cursor < bytes.len() {
            match bytes[cursor] {
                b'"' => {
                    cursor += 1;
                    closed = true;
                    break;
                }
                b'\\' if cursor + 1 < bytes.len() => {
                    if bytes[cursor + 1] == b'x' && cursor + 3 < bytes.len() {
                        let hex = std::str::from_utf8(&bytes[cursor + 2..=cursor + 3]).ok()?;
                        if let Ok(byte) = u8::from_str_radix(hex, 16) {
                            value.push(byte);
                            cursor += 4;
                            continue;
                        }
                    }
                    value.push(bytes[cursor + 1]);
                    cursor += 2;
                }
                byte => {
                    value.push(byte);
                    cursor += 1;
                }
            }
        }
        if !closed {
            return None;
        }
        fields.insert(key, String::from_utf8_lossy(&value).into_owned());
    }
    Some(fields)
}

fn is_removable(device: &BlockDevice) -> bool {
    device.transport == "usb" || device.removable
}

fn list() -> Result<i32> {
    let devices = scan_devices()?;
    let removable: Vec<&BlockDevice> = devices
        .iter()
        .filter(|device| is_removable(device))
        .collect();
    if removable.is_empty() {
        println!("No removable disks detected.");
        return Ok(0);
    }
    println!("Removable storage (disk and partition names are local device IDs):");
    for device in removable {
        let label = if device.label.is_empty() {
            "(no label)"
        } else {
            &device.label
        };
        let mount = if device.mountpoints.is_empty() {
            "not mounted"
        } else {
            &device.mountpoints
        };
        println!(
            "  /dev/{:<14} {:<5} {:<10} {:<20} {}",
            crate::util::terminal_safe(&device.name),
            crate::util::terminal_safe(&device.kind),
            crate::util::terminal_safe(&device.size),
            crate::util::terminal_safe(label),
            crate::util::terminal_safe(mount)
        );
    }
    println!(
        "Use `werlist99 usb eject <disk-name>` to unmount and safely power off a removable disk."
    );
    Ok(0)
}

fn eject(requested: &str) -> Result<()> {
    let name = requested.strip_prefix("/dev/").unwrap_or(requested);
    if !valid_device_name(name) {
        bail!(
            "invalid device name; use the disk name shown by `werlist99 usb list`, for example sdb"
        );
    }
    let devices = scan_devices()?;
    let Some(disk) = devices
        .iter()
        .find(|device| device.name == name && device.kind == "disk" && is_removable(device))
    else {
        bail!("{name} is not a detected removable disk; refusing to eject it");
    };
    if !crate::util::command_exists("udisksctl") {
        bail!("udisksctl is required for safe user-authorized eject; install udisks2");
    }
    let partitions: Vec<&BlockDevice> = devices
        .iter()
        .filter(|device| device.parent == name || device.name == name)
        .filter(|device| !device.mountpoints.is_empty())
        .collect();
    for partition in partitions {
        if !valid_device_name(&partition.name) {
            bail!("lsblk returned an unsafe partition name; refusing to unmount it");
        }
        let output = Command::new("udisksctl")
            .args(["unmount", "-b"])
            .arg(format!("/dev/{}", partition.name))
            .output()
            .with_context(|| format!("unmounting /dev/{}", partition.name))?;
        if !output.status.success() {
            bail!(
                "could not unmount /dev/{}: {}",
                partition.name,
                crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
            );
        }
        println!(
            "{}",
            crate::util::terminal_safe(String::from_utf8_lossy(&output.stdout).trim())
        );
    }
    let output = Command::new("udisksctl")
        .args(["power-off", "-b"])
        .arg(format!("/dev/{}", disk.name))
        .output()
        .with_context(|| format!("powering off /dev/{}", disk.name))?;
    if !output.status.success() {
        bail!(
            "all mounted partitions were unmounted, but power-off failed: {}",
            crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
        );
    }
    println!(
        "{}",
        crate::util::terminal_safe(String::from_utf8_lossy(&output.stdout).trim())
    );
    Ok(())
}

fn auto_mount(action: &str) -> Result<i32> {
    match action {
        "status" => {
            for property in ["/automount-drives", "/automount-media"] {
                let result = Command::new("xfconf-query")
                    .args(["--channel", "thunar-volman", "--property", property])
                    .output();
                match result {
                    Ok(output) if output.status.success() => println!(
                        "{property}: {}",
                        crate::util::terminal_safe(String::from_utf8_lossy(&output.stdout).trim())
                    ),
                    _ => println!(
                        "{property}: unknown (Thunar volume settings are unavailable or unset)"
                    ),
                }
            }
            Ok(0)
        }
        "on" | "off" => {
            let value = if action == "on" { "true" } else { "false" };
            for property in ["/automount-drives", "/automount-media"] {
                let output = Command::new("xfconf-query")
                    .args([
                        "--channel",
                        "thunar-volman",
                        "--property",
                        property,
                        "--create",
                        "--type",
                        "bool",
                        "--set",
                        value,
                    ])
                    .output()
                    .with_context(|| {
                        "running xfconf-query; install xfconf and use the desktop session"
                    })?;
                if !output.status.success() {
                    bail!(
                        "could not set {property}: {}",
                        crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
                    );
                }
            }
            println!("Thunar removable-media auto-mount is {action} for this user.");
            Ok(0)
        }
        other => bail!("unknown auto-mount setting: {other}; use status, on, or off"),
    }
}

fn watch() -> Result<i32> {
    if !crate::util::command_exists("notify-send") {
        bail!("notify-send is unavailable; install libnotify to watch for removable media alerts");
    }
    println!("Watching for new removable disks. Press Ctrl-C to stop.");
    let mut known: BTreeSet<String> = scan_devices()?
        .into_iter()
        .filter(|device| device.kind == "disk" && is_removable(device))
        .map(|device| device.name)
        .collect();
    loop {
        thread::sleep(Duration::from_secs(3));
        let current: Vec<BlockDevice> = scan_devices()?
            .into_iter()
            .filter(|device| device.kind == "disk" && is_removable(device))
            .collect();
        let mut present = BTreeSet::new();
        for device in current {
            present.insert(device.name.clone());
            if known.insert(device.name.clone()) {
                let safe_name = crate::util::terminal_safe(&device.name);
                let safe_size = crate::util::terminal_safe(&device.size);
                let detail =
                    format!("/dev/{safe_name} ({safe_size}) — inspect with werlist99 usb list");
                let _ = Command::new("notify-send")
                    .arg("--")
                    .arg("Werlist99 removable media detected")
                    .arg(&detail)
                    .status();
                println!("Detected /dev/{safe_name} ({safe_size})");
            }
        }
        known = present;
    }
}

fn valid_device_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lsblk_quoted_pairs_and_hex_escaped_spaces() {
        let fields = parse_pairs("NAME=\"sdb1\" TYPE=\"part\" RM=\"1\" LABEL=\"My\\x20Drive\" MOUNTPOINTS=\"/run/media/user/My\\x20Drive\"").unwrap();
        assert_eq!(fields.get("NAME").map(String::as_str), Some("sdb1"));
        assert_eq!(fields.get("LABEL").map(String::as_str), Some("My Drive"));
        assert_eq!(
            fields.get("MOUNTPOINTS").map(String::as_str),
            Some("/run/media/user/My Drive")
        );
        let unicode = parse_pairs("NAME=\"sdb1\" LABEL=\"caf\\xc3\\xa9\"").unwrap();
        assert_eq!(unicode.get("LABEL").map(String::as_str), Some("café"));
    }

    #[test]
    fn rejects_paths_and_non_removable_devices() {
        assert!(valid_device_name("sdb"));
        assert!(!valid_device_name("../../sda"));
        assert!(!valid_device_name("-sda"));
        let internal = BlockDevice {
            name: "nvme0n1".to_owned(),
            kind: "disk".to_owned(),
            transport: "nvme".to_owned(),
            removable: false,
            label: String::new(),
            size: String::new(),
            mountpoints: String::new(),
            parent: String::new(),
        };
        assert!(!is_removable(&internal));
    }
}
