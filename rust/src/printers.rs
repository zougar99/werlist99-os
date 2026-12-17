use anyhow::{bail, Context, Result};
use std::io::Write;
use std::net::Ipv6Addr;
use std::process::{Command, Stdio};

pub fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str).unwrap_or("help") {
        "list" | "discover" | "diagnose" => discover(),
        "add" => {
            let name = required(
                args,
                1,
                "usage: werlist99 printers add <name> <ipp[s]://host/ipp/print>",
            )?;
            let uri = required(
                args,
                2,
                "usage: werlist99 printers add <name> <ipp[s]://host/ipp/print>",
            )?;
            add_printer(name, uri)?;
            Ok(0)
        }
        "test" => {
            let name = required(args, 1, "usage: werlist99 printers test <name>")?;
            test_page(name)?;
            Ok(0)
        }
        "help" | "--help" | "-h" => {
            usage();
            Ok(0)
        }
        other => bail!("unknown printers action: {other}; run werlist99 printers help"),
    }
}

fn required<'a>(args: &'a [String], index: usize, message: &str) -> Result<&'a str> {
    args.get(index)
        .map(String::as_str)
        .ok_or_else(|| anyhow::anyhow!("{}", message))
}

fn usage() {
    println!(
        "Werlist99 printer and scanner helper\n\
         Usage:\n\
         werlist99 printers list\n\
         werlist99 printers add <name> <ipp[s]://host/ipp/print>\n\
         werlist99 printers test <name>\n\
         The add action changes the system CUPS configuration and may request admin access."
    );
}

fn discover() -> Result<i32> {
    println!("Printers:");
    show_command("lpstat", &["-p", "-d"]);
    println!("\nDiscovered printer backends:");
    show_command("lpinfo", &["-v"]);
    println!("\nScanners:");
    show_command("scanimage", &["-L"]);
    println!("\nIf a scanner is missing, check the device connection and SANE backend support.");
    Ok(0)
}

fn show_command(program: &str, args: &[&str]) {
    match Command::new(program).args(args).output() {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stdout.trim().is_empty() && stderr.trim().is_empty() {
                println!("  (no devices reported; command exited {})", output.status);
            } else {
                for line in stdout.lines().chain(stderr.lines()) {
                    println!("  {}", crate::util::terminal_safe(line));
                }
            }
        }
        Err(_) => println!("  {program} is not installed or not available"),
    }
}

fn add_printer(name: &str, uri: &str) -> Result<()> {
    if !valid_printer_name(name) {
        bail!("printer name must contain only letters, digits, dot, underscore, or dash (max 64 chars)");
    }
    if !valid_ipp_uri(uri) {
        bail!("printer URI must be a simple ipp:// or ipps:// address without credentials or query strings");
    }
    if !crate::util::command_exists("lpadmin") {
        bail!("CUPS administration tool lpadmin is unavailable; install/enable CUPS first");
    }
    println!("Adding system printer '{name}' at {uri} using the driverless IPP Everywhere model.");
    let mut command = if is_root() {
        Command::new("lpadmin")
    } else if crate::util::command_exists("sudo") {
        let mut command = Command::new("sudo");
        command.arg("lpadmin");
        command
    } else {
        bail!("administrator permission is required (run from an admin account or install sudo)");
    };
    let output = command
        .args(["-p", name, "-v", uri, "-m", "everywhere", "-E"])
        .output()
        .context("running CUPS lpadmin")?;
    if !output.status.success() {
        bail!(
            "lpadmin failed: {}",
            crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
        );
    }
    println!("Printer added. Check it with `werlist99 printers list` and send a test page with `werlist99 printers test {name}`.");
    Ok(())
}

fn is_root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .is_some_and(|output| String::from_utf8_lossy(&output.stdout).trim() == "0")
}

fn test_page(name: &str) -> Result<()> {
    if !valid_printer_name(name) {
        bail!("invalid printer name");
    }
    let mut child = Command::new("lp")
        .args(["-d", name, "-t", "Werlist99 test page"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("starting lp; install/enable CUPS if unavailable")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(
            b"Werlist99 printer test page\n\nIf you can read this, printing is working.\n",
        )?;
    }
    let output = child
        .wait_with_output()
        .context("waiting for CUPS print job")?;
    if !output.status.success() {
        bail!(
            "test page was not queued: {}",
            crate::util::terminal_safe(String::from_utf8_lossy(&output.stderr).trim())
        );
    }
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        println!("{}", crate::util::terminal_safe(line));
    }
    println!("Test page queued for {name}.");
    Ok(())
}

fn valid_printer_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.as_bytes()[0].is_ascii_alphanumeric()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn valid_ipp_uri(uri: &str) -> bool {
    let Some((scheme, remainder)) = uri.split_once("://") else {
        return false;
    };
    if !matches!(scheme, "ipp" | "ipps")
        || uri
            .chars()
            .any(|character| character.is_whitespace() || matches!(character, '@' | '?' | '#'))
    {
        return false;
    }
    let Some((authority, path)) = remainder.split_once('/') else {
        return false;
    };
    !path.is_empty()
        && valid_ipp_authority(authority)
        && path
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/._~-".contains(&byte))
        && !path.split('/').any(|part| matches!(part, "." | ".."))
}

fn valid_ipp_authority(authority: &str) -> bool {
    if let Some(rest) = authority.strip_prefix('[') {
        let Some((address, suffix)) = rest.split_once(']') else {
            return false;
        };
        let Ok(_address) = address.parse::<Ipv6Addr>() else {
            return false;
        };
        if suffix.is_empty() {
            return true;
        }
        return suffix.strip_prefix(':').is_some_and(valid_port);
    }
    let mut fields = authority.split(':');
    let Some(host) = fields.next() else {
        return false;
    };
    if !valid_host_name(host) {
        return false;
    }
    match fields.next() {
        None => true,
        Some(port) => valid_port(port) && fields.next().is_none(),
    }
}

fn valid_host_name(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphanumeric)
                && label
                    .as_bytes()
                    .last()
                    .is_some_and(u8::is_ascii_alphanumeric)
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
}

fn valid_port(port: &str) -> bool {
    port.parse::<u16>().is_ok_and(|number| number != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_printer_names_and_ipp_uris_before_privileged_call() {
        assert!(valid_printer_name("office_printer-1"));
        assert!(!valid_printer_name("../../etc/passwd"));
        assert!(!valid_printer_name("-printer"));
        assert!(valid_ipp_uri("ipps://printer.local:631/ipp/print"));
        assert!(valid_ipp_uri("ipp://192.168.1.12/ipp/print"));
        assert!(valid_ipp_uri("ipps://[2001:db8::1]:631/ipp/print"));
        assert!(!valid_ipp_uri("ipp://]malformed[/ipp/print"));
        assert!(!valid_ipp_uri("ipp://printer.local:70000/ipp/print"));
        assert!(!valid_ipp_uri("ipp://printer.local/../admin"));
        assert!(!valid_ipp_uri("http://printer.local/ipp/print"));
        assert!(!valid_ipp_uri("ipp://user:secret@printer.local/ipp/print"));
        assert!(!valid_ipp_uri("ipp://printer.local/ipp/print?admin=1"));
    }
}
