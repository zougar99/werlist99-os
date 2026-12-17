use anyhow::{bail, Context, Result};
use std::collections::BTreeSet;
use std::process::Command;

const RELEVANT_KEYS: &[&str] = &[
    "SMART overall-health",
    "SMART Health Status",
    "Critical Warning",
    "Temperature",
    "Percentage Used",
    "Available Spare",
    "Reallocated_Sector_Ct",
    "Current_Pending_Sector",
    "Offline_Uncorrectable",
    "Media_Wearout_Indicator",
    "Percentage Lifetime Used",
];

pub fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str).unwrap_or("report") {
        "report" | "status" => report(),
        "help" | "--help" | "-h" => {
            usage();
            Ok(0)
        }
        other => bail!("unknown disk-health action: {other}; run werlist99 disk-health help"),
    }
}

fn usage() {
    println!(
        "Werlist99 disk health report\n\
         Usage: werlist99 disk-health [report|status]\n\
         Reads local SMART data using smartctl. It never changes disk settings.\n\
         Install smartmontools if smartctl is not available."
    );
}

fn report() -> Result<i32> {
    if !crate::util::command_exists("smartctl") {
        bail!("smartctl is not installed; install smartmontools to read local disk health data");
    }
    let scan = Command::new("smartctl")
        .arg("--scan")
        .output()
        .context("running smartctl --scan")?;
    if !scan.status.success() {
        bail!(
            "smartctl --scan failed: {}",
            crate::util::terminal_safe(String::from_utf8_lossy(&scan.stderr).trim())
        );
    }
    let scan_text = String::from_utf8_lossy(&scan.stdout);
    let devices: BTreeSet<String> = scan_text
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|device| safe_device_path(device))
        .map(str::to_owned)
        .collect();
    if devices.is_empty() {
        println!("No SMART-capable disks were found by smartctl.");
        println!("Some USB bridges and virtual disks do not expose SMART data.");
        return Ok(0);
    }

    println!("Local disk health (SMART; no data is uploaded):");
    for device in devices {
        println!("\n{device}");
        let output = Command::new("smartctl")
            .args(["-H", "-A", &device])
            .output()
            .with_context(|| format!("reading SMART data from {device}"))?;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let summary = smart_summary(&text);
        let warnings = smart_warnings(&text);
        if summary.is_empty() {
            println!("  No familiar SMART summary fields were returned.");
            println!("  Check the device manually with: smartctl -a {device}");
        } else {
            for line in summary {
                println!("  {}", crate::util::terminal_safe(&line));
            }
        }
        for warning in warnings {
            println!("  WARNING: {}", crate::util::terminal_safe(&warning));
        }
        if !output.status.success() {
            println!("  Note: smartctl returned {}; data may be incomplete or require device permissions.", output.status);
        }
    }
    Ok(0)
}

fn safe_device_path(path: &str) -> bool {
    let Some(suffix) = path.strip_prefix("/dev/") else {
        return false;
    };
    !suffix.is_empty()
        && suffix.split('/').all(|component| {
            !component.is_empty()
                && component != "."
                && component != ".."
                && component
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte))
        })
}

fn smart_summary(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| {
            !line.is_empty()
                && RELEVANT_KEYS.iter().any(|key| {
                    line.to_ascii_lowercase()
                        .contains(&key.to_ascii_lowercase())
                })
        })
        .map(str::to_owned)
        .collect()
}

fn smart_warnings(text: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    for line in text.lines().map(str::trim) {
        let lower = line.to_ascii_lowercase();
        if lower.contains("smart overall-health") || lower.contains("smart health status") {
            let result = line
                .split_once(':')
                .map(|(_, value)| value.trim())
                .unwrap_or("");
            let status = result.to_ascii_uppercase();
            if !matches!(status.as_str(), "PASSED" | "PASSED!" | "OK") {
                warnings.push(format!("drive health reports '{result}'"));
            }
        } else if lower.contains("critical warning") {
            if let Some(value) = line.split_once(':').map(|(_, value)| value.trim()) {
                let nonzero = value
                    .strip_prefix("0x")
                    .and_then(|digits| {
                        u64::from_str_radix(digits.split_whitespace().next().unwrap_or(""), 16).ok()
                    })
                    .or_else(|| value.split_whitespace().next()?.parse::<u64>().ok());
                if nonzero.is_some_and(|number| number != 0) {
                    warnings.push(format!("NVMe critical-warning field is {value}"));
                }
            }
        } else if lower.contains("available spare") {
            if let Some(value) = trailing_number(line) {
                if value < 10 {
                    warnings.push(format!("available spare is low ({value}%)"));
                }
            }
        } else if lower.contains("percentage used") || lower.contains("percentage lifetime used") {
            if let Some(value) = trailing_number(line) {
                if value >= 80 {
                    warnings.push(format!("reported media wear is {value}%"));
                }
            }
        } else if lower.contains("temperature") {
            if let Some(value) = trailing_number(line) {
                if value >= 70 {
                    warnings.push(format!("reported drive temperature is high ({value}°C)"));
                }
            }
        } else if lower.contains("reallocated_sector_ct")
            || lower.contains("current_pending_sector")
            || lower.contains("offline_uncorrectable")
        {
            if trailing_number(line).is_some_and(|value| value > 0) {
                warnings.push(format!("SMART error counter is non-zero: {line}"));
            }
        }
    }
    warnings
}

fn trailing_number(line: &str) -> Option<u64> {
    line.split_whitespace().rev().find_map(|field| {
        field
            .trim_matches(|character: char| !character.is_ascii_digit())
            .parse()
            .ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_smart_health_temperature_and_wear_fields() {
        let output = "SMART overall-health self-assessment test result: PASSED\nTemperature_Celsius 0x0022   039   050   000    Old_age   Always       -       34\nPercentage Used:                    3%\nSerial Number: private\n";
        let summary = smart_summary(output);
        assert_eq!(summary.len(), 3);
        assert!(summary[0].contains("PASSED"));
        assert!(summary[1].contains("Temperature_Celsius"));
        assert!(summary[2].contains("Percentage Used"));
        assert!(!summary.iter().any(|line| line.contains("Serial Number")));
    }

    #[test]
    fn flags_failed_health_wear_temperature_and_nvme_warnings() {
        let output = "SMART overall-health self-assessment test result: FAILED!\nCritical Warning: 0x02\nAvailable Spare: 4%\nPercentage Used: 91%\nTemperature: 76 Celsius\n";
        let warnings = smart_warnings(output);
        assert_eq!(warnings.len(), 5);
        assert!(warnings.iter().any(|warning| warning.contains("FAILED")));
        assert!(warnings.iter().any(|warning| warning.contains("91%")));
        assert!(
            smart_warnings("SMART overall-health self-assessment test result: NOT PASSED\n")
                .iter()
                .any(|warning| warning.contains("NOT PASSED"))
        );
    }

    #[test]
    fn device_paths_must_be_simple_dev_paths() {
        assert!(safe_device_path("/dev/nvme0n1"));
        assert!(!safe_device_path("nvme0n1"));
        assert!(!safe_device_path("/dev/../../etc/passwd"));
        assert!(!safe_device_path("/dev/sda;id"));
    }
}
