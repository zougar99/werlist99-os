use anyhow::{bail, Context, Result};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Transaction {
    started: String,
    changes: Vec<String>,
    completed: bool,
}

pub fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str).unwrap_or("list") {
        "list" => {
            let limit = args
                .get(1)
                .map(|value| parse_limit(value))
                .transpose()?
                .unwrap_or(10);
            list(limit)
        }
        "show" => {
            let id = args
                .get(1)
                .context("usage: werlist99 history show <recent-number>")?;
            show(parse_limit(id)?)
        }
        "help" | "--help" | "-h" => {
            usage();
            Ok(0)
        }
        other => bail!("unknown history action: {other}; run werlist99 history help"),
    }
}

fn usage() {
    println!(
        "Werlist99 package transaction history\n\
         Usage:\n\
         werlist99 history list [count]\n\
         werlist99 history show <recent-number>\n\
         Reads /var/log/pacman.log locally and makes no package changes.\n\
         Recovery is manual and depends on available snapshots; no automatic downgrade is attempted."
    );
}

fn parse_limit(value: &str) -> Result<usize> {
    let number: usize = value
        .parse()
        .context("transaction number/count must be an integer")?;
    if !(1..=100).contains(&number) {
        bail!("transaction number/count must be between 1 and 100");
    }
    Ok(number)
}

fn log_path() -> PathBuf {
    std::env::var_os("WERLIST99_PACMAN_LOG")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/var/log/pacman.log"))
}

fn load_transactions() -> Result<Vec<Transaction>> {
    let path = log_path();
    let content =
        fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(parse_transactions(&content))
}

fn parse_transactions(content: &str) -> Vec<Transaction> {
    let mut transactions = Vec::new();
    let mut current: Option<Transaction> = None;
    for line in content.lines() {
        let Some((timestamp, message)) = parse_alpm_line(line) else {
            continue;
        };
        match message {
            "transaction started" => {
                if let Some(previous) = current.take() {
                    transactions.push(previous);
                }
                current = Some(Transaction {
                    started: timestamp.to_owned(),
                    changes: Vec::new(),
                    completed: false,
                });
            }
            "transaction completed" => {
                if let Some(mut transaction) = current.take() {
                    transaction.completed = true;
                    transactions.push(transaction);
                }
            }
            other if is_package_change(other) => {
                if let Some(transaction) = current.as_mut() {
                    transaction.changes.push(other.to_owned());
                }
            }
            _ => {}
        }
    }
    if let Some(transaction) = current {
        transactions.push(transaction);
    }
    transactions
}

fn parse_alpm_line(line: &str) -> Option<(&str, &str)> {
    let without_open = line.strip_prefix('[')?;
    let (timestamp, rest) = without_open.split_once("] [ALPM] ")?;
    Some((timestamp, rest))
}

fn is_package_change(message: &str) -> bool {
    [
        "installed ",
        "upgraded ",
        "downgraded ",
        "reinstalled ",
        "removed ",
    ]
    .iter()
    .any(|prefix| message.starts_with(prefix))
}

fn list(limit: usize) -> Result<i32> {
    let transactions = load_transactions()?;
    if transactions.is_empty() {
        println!(
            "No pacman transactions were found in {}.",
            log_path().display()
        );
        return Ok(0);
    }
    println!("Recent pacman transactions (number 1 is the newest):");
    for (index, transaction) in transactions.iter().rev().take(limit).enumerate() {
        println!(
            "  #{:<3} {}  {} change(s)  {}",
            index + 1,
            crate::util::terminal_safe(&transaction.started),
            transaction.changes.len(),
            if transaction.completed {
                "complete"
            } else {
                "incomplete"
            }
        );
    }
    println!("Use `werlist99 history show <number>` for package details.");
    Ok(0)
}

fn show(number: usize) -> Result<i32> {
    let transactions = load_transactions()?;
    let transaction = transactions
        .iter()
        .rev()
        .nth(number - 1)
        .with_context(|| format!("transaction #{number} was not found"))?;
    println!(
        "Transaction #{number}: {}",
        crate::util::terminal_safe(&transaction.started)
    );
    println!(
        "Status: {}",
        if transaction.completed {
            "complete"
        } else {
            "incomplete"
        }
    );
    if transaction.changes.is_empty() {
        println!("  (no package changes recorded)");
    } else {
        for change in &transaction.changes {
            println!("  {}", crate::util::terminal_safe(change));
        }
    }

    let day = transaction
        .started
        .split('T')
        .next()
        .unwrap_or(&transaction.started);
    let snapshots = accessible_snapshots();
    let matching: Vec<&str> = snapshots
        .lines()
        .filter(|line| line.contains(day))
        .collect();
    if matching.is_empty() {
        println!("\nNo same-day Snapper snapshot was visible. Check `werlist99 snapshot list` before attempting recovery.");
    } else {
        println!(
            "\nSame-day Snapper entries (check timestamps and descriptions before restoring):"
        );
        for snapshot in matching {
            println!("  {}", crate::util::terminal_safe(snapshot));
        }
        println!("Recovery is not automatic. Back up important files before using `werlist99 snapshot restore <number>`. ");
    }
    println!("\nThis report does not install, remove, or downgrade packages.");
    Ok(0)
}

fn accessible_snapshots() -> String {
    Command::new("snapper")
        .args(["-c", "root", "list", "--columns", "number,date,description"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_completed_and_interrupted_transactions() {
        let log = "[2026-12-15T10:00:00+0000] [ALPM] transaction started\n[2026-12-15T10:00:01+0000] [ALPM] upgraded linux (6.1 -> 6.2)\n[2026-12-15T10:00:02+0000] [ALPM] transaction completed\n[2026-12-15T11:00:00+0000] [ALPM] transaction started\n[2026-12-15T11:00:01+0000] [ALPM] removed old-package (1.0)\n";
        let parsed = parse_transactions(log);
        assert_eq!(parsed.len(), 2);
        assert!(parsed[0].completed);
        assert_eq!(parsed[0].changes, ["upgraded linux (6.1 -> 6.2)"]);
        assert!(!parsed[1].completed);
        assert_eq!(parsed[1].changes, ["removed old-package (1.0)"]);
    }

    #[test]
    fn ignores_non_transaction_alpm_messages() {
        let log = "[2026-12-15T10:00:00+0000] [ALPM] transaction started\n[2026-12-15T10:00:01+0000] [ALPM] running '20-systemd-sysusers.hook'...\n[2026-12-15T10:00:02+0000] [ALPM] transaction completed\n";
        let parsed = parse_transactions(log);
        assert_eq!(parsed.len(), 1);
        assert!(parsed[0].changes.is_empty());
    }

    #[test]
    fn bounds_user_requested_history_count() {
        assert!(parse_limit("10").is_ok());
        assert!(parse_limit("0").is_err());
        assert!(parse_limit("101").is_err());
    }
}
