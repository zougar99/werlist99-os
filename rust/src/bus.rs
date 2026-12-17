use anyhow::{bail, Result};
use std::io::Read;
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use zbus::blocking::{connection::Builder, Connection, Proxy};
use zbus::fdo;

const SERVICE: &str = "org.werlist99.Settings";
const PATH: &str = "/org/werlist99/Settings";
const IFACE: &str = "org.werlist99.Settings";

struct SettingsService;

#[zbus::interface(name = "org.werlist99.Settings")]
impl SettingsService {
    fn get(&self, key: &str) -> fdo::Result<String> {
        Ok(crate::config::get_setting(key).unwrap_or_default())
    }

    fn set(&self, key: &str, value: &str) -> fdo::Result<String> {
        crate::config::set_user_setting(key, value)
            .map(|()| "ok".to_owned())
            .map_err(|error| fdo::Error::Failed(error.to_string()))
    }

    fn get_features(&self) -> Vec<String> {
        crate::config::features_status()
    }

    fn run_cli(&self, argv: Vec<String>) -> String {
        run_cli(&argv)
    }

    fn status(&self) -> String {
        format!("werlist99-bus online (pid {})", std::process::id())
    }
}

pub fn run(args: &[String]) -> Result<i32> {
    let Some(command) = args.first().map(String::as_str) else {
        print_usage();
        return Ok(0);
    };
    match command {
        "serve" => {
            serve()?;
        }
        "status" => println!("{}", client_call("Status", &[])),
        "get" => {
            let key = args.get(1).map(String::as_str).unwrap_or("");
            println!("{}", crate::config::get_setting(key).unwrap_or_default());
        }
        "set" => {
            if args.len() < 3 {
                eprintln!("usage: werlist99-bus set <key> <value>");
                return Ok(2);
            }
            println!("{}", client_call("Set", &args[1..3]));
        }
        "features" => println!("{}", crate::config::features_status().join("\n")),
        "call" => {
            let method = args.get(1).map(String::as_str).unwrap_or("Status");
            let values = args.get(2..).unwrap_or_default();
            println!("{}", client_call(method, values));
        }
        "run" => println!("{}", run_cli(args.get(1..).unwrap_or_default())),
        "help" | "--help" | "-h" => print_usage(),
        unknown => {
            eprintln!("unknown command: {unknown}");
            return Ok(2);
        }
    }
    Ok(0)
}

fn print_usage() {
    println!(
        "Werlist99 Settings D-Bus backend\n\
         Usage:\n\
         werlist99-bus serve                    run the session D-Bus service\n\
         werlist99-bus status                   check service availability\n\
         werlist99-bus get <key>                read one setting\n\
         werlist99-bus set <key> <value>        write a user-scope setting\n\
         werlist99-bus features                 list feature statuses\n\
         werlist99-bus call <method> [args...]  invoke a D-Bus method\n\
         werlist99-bus run <argv...>            run an allow-listed read-only CLI"
    );
}

fn serve() -> Result<i32> {
    let _connection = Builder::session()?
        .name(SERVICE)?
        .serve_at(PATH, SettingsService)?
        .build()?;
    loop {
        thread::park();
    }
}

fn client_call(method: &str, args: &[String]) -> String {
    if !matches!(method, "Get" | "Set" | "GetFeatures" | "RunCli" | "Status") {
        return format!("error: unknown method: {method}");
    }
    let result = (|| -> Result<String> {
        let connection = Connection::session()?;
        let proxy = Proxy::new(&connection, SERVICE, PATH, IFACE)?;
        match method {
            "Get" => {
                let key = args.first().map(String::as_str).unwrap_or("");
                Ok(proxy.call("Get", &(key,))?)
            }
            "Set" => {
                let key = args.first().map(String::as_str).unwrap_or("");
                let value = args.get(1).map(String::as_str).unwrap_or("");
                Ok(proxy.call("Set", &(key, value))?)
            }
            "GetFeatures" => {
                let features: Vec<String> = proxy.call("GetFeatures", &())?;
                Ok(features.join("\n"))
            }
            "RunCli" => {
                let argv = args.to_vec();
                Ok(proxy.call("RunCli", &(argv,))?)
            }
            "Status" => Ok(proxy.call("Status", &())?),
            _ => unreachable!(),
        }
    })();
    result.unwrap_or_else(|error| format!("error: {error}"))
}

const SAFE_COMMANDS: &[(&str, &[&[&str]])] = &[
    ("doctor", &[&[]]),
    ("info", &[&[]]),
    ("status", &[&[]]),
    ("version", &[&[]]),
    ("features", &[&["list"]]),
    ("layout", &[&["current"], &["list"]]),
    ("boot", &[&["list"], &["detect"]]),
    ("vault", &[&["status"]]),
    ("bandwidth", &[&["list"], &["status"]]),
    ("privacy", &[&["dashboard"]]),
    ("child", &[&["status"]]),
    ("focus", &[&["status"]]),
    ("night", &[&["status"]]),
    ("screentime", &[&["status"], &["report"]]),
    ("clipboard", &[&["list"], &["backend"]]),
    ("sandbox", &[&["status"]]),
    ("touch", &[&["status"]]),
    ("search", &[&["plugins"]]),
];

pub fn run_cli(argv: &[String]) -> String {
    const BLOCKED: &str = "blocked: only allow-listed read-only werlist99 commands are allowed";
    if argv.len() < 2 || argv[0] != "werlist99" {
        return BLOCKED.to_owned();
    }

    let command = argv[1].as_str();
    let tail = &argv[2..];
    let allowed = if command == "settings" {
        (tail.len() == 1 && tail[0] == "list") || (tail.len() == 2 && tail[0] == "get")
    } else {
        SAFE_COMMANDS.iter().any(|(name, tails)| {
            *name == command
                && tails.iter().any(|allowed_tail| {
                    tail.iter()
                        .map(String::as_str)
                        .eq(allowed_tail.iter().copied())
                })
        })
    };
    if !allowed {
        return BLOCKED.to_owned();
    }

    let executable =
        std::env::var_os("WERLIST99_CLI").unwrap_or_else(|| "/usr/local/bin/werlist99".into());
    let mut process = Command::new(executable);
    process.args(&argv[1..]);
    match output_with_timeout(process, Duration::from_secs(30)) {
        Ok(output) => {
            let mut stdout = String::from_utf8_lossy(&output.stdout)
                .trim_end()
                .to_owned();
            let stderr = String::from_utf8_lossy(&output.stderr)
                .trim_end()
                .to_owned();
            if !output.status.success() && !stderr.is_empty() {
                if !stdout.is_empty() {
                    stdout.push('\n');
                }
                stdout.push_str(&stderr);
            }
            if stdout.is_empty() && !output.status.success() {
                return format!("command failed with exit code {}", exit_code(output.status));
            }
            stdout
        }
        Err(error) => format!("command failed: {error}"),
    }
}

struct CapturedOutput {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn output_with_timeout(mut command: Command, timeout: Duration) -> Result<CapturedOutput> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let stdout = child.stdout.take().expect("stdout was piped");
    let stderr = child.stderr.take().expect("stderr was piped");
    let stdout_reader = thread::spawn(move || read_all(stdout));
    let stderr_reader = thread::spawn(move || read_all(stderr));
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            bail!("command timed out after {} seconds", timeout.as_secs());
        }
        thread::sleep(Duration::from_millis(50));
    };
    Ok(CapturedOutput {
        status,
        stdout: stdout_reader.join().unwrap_or_default(),
        stderr: stderr_reader.join().unwrap_or_default(),
    })
}

fn read_all<R: Read>(mut input: R) -> Vec<u8> {
    let mut bytes = Vec::new();
    let _ = input.read_to_end(&mut bytes);
    bytes
}

fn exit_code(status: ExitStatus) -> i32 {
    status.code().unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_cli_allow_list_is_exact() {
        let allowed = vec![
            "werlist99".to_owned(),
            "layout".to_owned(),
            "list".to_owned(),
        ];
        let blocked = vec![
            "werlist99".to_owned(),
            "mode".to_owned(),
            "gaming".to_owned(),
            "on".to_owned(),
        ];
        assert!(!run_cli(&allowed).starts_with("blocked:"));
        assert!(run_cli(&blocked).starts_with("blocked:"));
    }
}
