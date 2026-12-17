use anyhow::{bail, Context, Result};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SHARE_TTL: Duration = Duration::from_secs(10 * 60);
const MAX_REQUEST_BYTES: usize = 8192;

pub fn run(args: &[String]) -> Result<i32> {
    match args.first().map(String::as_str).unwrap_or("help") {
        "send" => send(&args[1..]),
        "help" | "--help" | "-h" => {
            usage();
            Ok(0)
        }
        other => bail!("unknown share action: {other}; run werlist99 share help"),
    }
}

fn usage() {
    println!(
        "Werlist99 private local file drop\n\
         Usage: werlist99 share send <file> [--encrypt] [--port <port>] [--bind <ip>]\n\
         The one-time link is served directly from this device for up to 10 minutes.\n\
         The recipient must open the page and explicitly click Download.\n\
         Plain HTTP is not encrypted: use a trusted LAN, or --encrypt and share\n\
         the GPG passphrase through a separate channel."
    );
}

fn send(args: &[String]) -> Result<i32> {
    let Some(file_arg) = args.first() else {
        usage();
        bail!("a file path is required");
    };
    let original = PathBuf::from(file_arg);
    let metadata =
        fs::metadata(&original).with_context(|| format!("reading {}", original.display()))?;
    if !metadata.is_file() {
        bail!("only regular files can be shared");
    }
    let mut bind_ip = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
    let mut port = 0_u16;
    let mut encrypt = false;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--encrypt" => encrypt = true,
            "--bind" => {
                index += 1;
                let value = args.get(index).context("--bind requires an IP address")?;
                bind_ip = IpAddr::from_str(value).context("--bind must be an IP address")?;
            }
            "--port" => {
                index += 1;
                let value = args.get(index).context("--port requires a port number")?;
                port = value
                    .parse()
                    .context("--port must be between 0 and 65535")?;
            }
            other => bail!("unknown share option: {other}"),
        }
        index += 1;
    }

    let (served_path, download_name, temporary_dir) = prepare_file(&original, encrypt)?;
    let result = serve_file(&served_path, &download_name, bind_ip, port, encrypt);
    if let Some(directory) = temporary_dir {
        let _ = fs::remove_dir_all(directory);
    }
    result?;
    Ok(0)
}

fn prepare_file(original: &Path, encrypt: bool) -> Result<(PathBuf, String, Option<PathBuf>)> {
    let original_name = original
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("shared-file");
    if !encrypt {
        return Ok((original.to_path_buf(), original_name.to_owned(), None));
    }
    if !crate::util::command_exists("gpg") {
        bail!("--encrypt needs GnuPG; install gnupg first");
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock is before the Unix epoch")?
        .as_nanos();
    let directory = state_home()
        .join("werlist99/share")
        .join(format!("{}-{stamp}", std::process::id()));
    create_private_dir(&directory)?;
    let encrypted = directory.join(format!("{}.gpg", safe_filename(original_name)));
    let status = Command::new("gpg")
        .args(["--symmetric", "--cipher-algo", "AES256", "--output"])
        .arg(&encrypted)
        .arg("--")
        .arg(original)
        .status()
        .context("starting GnuPG; use an interactive terminal to enter the passphrase")?;
    if !status.success() {
        let _ = fs::remove_dir_all(&directory);
        bail!("GnuPG encryption failed; no file was shared");
    }
    Ok((
        encrypted,
        format!("{}.gpg", safe_filename(original_name)),
        Some(directory),
    ))
}

fn state_home() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::util::home_dir().join(".local/state"))
}

fn create_private_dir(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = fs::DirBuilder::new();
        builder
            .recursive(true)
            .mode(0o700)
            .create(path)
            .with_context(|| format!("creating private temporary directory {}", path.display()))?;
    }
    #[cfg(not(unix))]
    fs::create_dir_all(path).with_context(|| format!("creating {}", path.display()))?;
    Ok(())
}

fn serve_file(
    path: &Path,
    filename: &str,
    bind_ip: IpAddr,
    port: u16,
    encrypted: bool,
) -> Result<()> {
    let listener = TcpListener::bind((bind_ip, port))
        .with_context(|| format!("binding local share server on {bind_ip}:{port}"))?;
    listener
        .set_nonblocking(true)
        .context("configuring local share listener")?;
    let local_port = listener.local_addr()?.port();
    let token = random_token()?;
    let urls = share_urls(bind_ip, local_port, &token);
    println!("Temporary local share (expires in 10 minutes; one download):");
    for url in &urls {
        println!("  {url}");
    }
    if !encrypted {
        eprintln!("WARNING: HTTP does not encrypt the file in transit. Use only a trusted LAN.");
    } else {
        println!("The file is GPG-encrypted. Send its passphrase to the recipient separately.");
        println!(
            "Recipient decrypts with: gpg --output <filename> --decrypt <downloaded-file.gpg>"
        );
    }
    if crate::util::command_exists("qrencode") {
        if let Some(url) = urls.first() {
            let _ = Command::new("qrencode")
                .args(["-t", "ANSIUTF8", url])
                .status();
        }
    } else {
        println!("Tip: install qrencode to display a terminal QR code.");
    }
    println!("Waiting for recipient confirmation in the browser...");
    println!("If it cannot connect, the firewall may need TCP port {local_port} allowed from your trusted LAN; do not disable the firewall on public Wi-Fi.");

    let deadline = Instant::now() + SHARE_TTL;
    let mut downloaded = false;
    while Instant::now() < deadline && !downloaded {
        match listener.accept() {
            Ok((mut stream, _peer)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
                match handle_request(
                    &mut stream,
                    path,
                    filename,
                    &token,
                    &mut downloaded,
                    encrypted,
                ) {
                    Ok(()) => {}
                    Err(error) => eprintln!("share request failed: {error:#}"),
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => return Err(error).context("accepting a local share connection"),
        }
    }
    if downloaded {
        println!("One-time download completed; the share is now closed.");
    } else {
        println!("Share expired without a completed download.");
    }
    Ok(())
}

fn share_urls(bind_ip: IpAddr, port: u16, token: &str) -> Vec<String> {
    let mut addresses = if bind_ip.is_unspecified() {
        local_interface_addresses(bind_ip.is_ipv6())
    } else {
        vec![bind_ip.to_string()]
    };
    if addresses.is_empty() {
        addresses.push(if bind_ip.is_ipv6() {
            "::1".to_owned()
        } else {
            "127.0.0.1".to_owned()
        });
    }
    addresses.sort();
    addresses.dedup();
    addresses
        .into_iter()
        .map(|address| {
            let host = match address.parse::<IpAddr>() {
                Ok(IpAddr::V6(ip)) => format!("[{ip}]"),
                Ok(IpAddr::V4(ip)) => ip.to_string(),
                Err(_) => address,
            };
            format!("http://{host}:{port}/{token}")
        })
        .collect()
}

fn local_interface_addresses(ipv6: bool) -> Vec<String> {
    let mut command = Command::new("ip");
    if ipv6 {
        command.args(["-6", "-o", "addr", "show", "scope", "global"]);
    } else {
        command.args(["-4", "-o", "addr", "show", "scope", "global"]);
    }
    let Ok(output) = command.output() else {
        return Vec::new();
    };
    let family = if ipv6 { "inet6" } else { "inet" };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let index = fields.iter().position(|field| *field == family)? + 1;
            fields.get(index)?.split('/').next().map(str::to_owned)
        })
        .filter(|address| {
            address.parse::<IpAddr>().is_ok_and(|ip| {
                let correct_family = if ipv6 { ip.is_ipv6() } else { ip.is_ipv4() };
                correct_family && !ip.is_loopback() && !ip.is_unspecified()
            })
        })
        .collect()
}

fn random_token() -> Result<String> {
    let mut bytes = [0_u8; 16];
    File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .context("reading secure random bytes for one-time share token")?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn handle_request(
    stream: &mut TcpStream,
    file_path: &Path,
    filename: &str,
    token: &str,
    downloaded: &mut bool,
    encrypted: bool,
) -> Result<()> {
    let request = read_request(stream)?;
    let mut fields = request.split_whitespace();
    let method = fields.next().unwrap_or_default();
    let route = fields.next().unwrap_or_default();
    if method != "GET" {
        return respond(
            stream,
            "405 Method Not Allowed",
            "text/plain",
            b"GET only",
            None,
        );
    }
    let (expected_page, expected_download) = routes(token);
    if *downloaded {
        return respond(
            stream,
            "410 Gone",
            "text/plain",
            b"This one-time share has already been used.",
            None,
        );
    }
    if route == expected_page {
        let body = landing_page(filename, token, encrypted);
        return respond(
            stream,
            "200 OK",
            "text/html; charset=utf-8",
            body.as_bytes(),
            Some("no-store"),
        );
    }
    if route == expected_download {
        let file =
            File::open(file_path).with_context(|| format!("opening {}", file_path.display()))?;
        let size = file.metadata()?.len();
        let safe_name = safe_filename(filename);
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {size}\r\nContent-Disposition: attachment; filename=\"{safe_name}\"\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
        )?;
        let copied = std::io::copy(&mut file.take(size), stream).context("sending shared file")?;
        stream.flush()?;
        if copied != size {
            bail!("shared file changed during download; the recipient may retry");
        }
        *downloaded = true;
        return Ok(());
    }
    respond(stream, "404 Not Found", "text/plain", b"Not found", None)
}

fn routes(token: &str) -> (String, String) {
    (format!("/{token}"), format!("/{token}/download"))
}

fn read_request(stream: &mut TcpStream) -> Result<String> {
    let mut request = Vec::with_capacity(1024);
    let mut buffer = [0_u8; 512];
    while request.len() < MAX_REQUEST_BYTES {
        let count = stream.read(&mut buffer).context("reading HTTP request")?;
        if count == 0 {
            break;
        }
        request.extend_from_slice(&buffer[..count]);
        if request.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
    }
    if !request.windows(4).any(|window| window == b"\r\n\r\n") {
        bail!("request headers are incomplete or too large");
    }
    String::from_utf8(request).context("request headers were not UTF-8")
}

fn respond(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    cache_control: Option<&str>,
) -> Result<()> {
    let cache = cache_control.unwrap_or("no-store");
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: {cache}\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

fn landing_page(filename: &str, token: &str, encrypted: bool) -> String {
    let safe_name = html_escape(filename);
    let download_url = format!("/{token}/download");
    let message = if encrypted {
        "This file is GPG-encrypted. Ask the sender for the passphrase through a separate trusted channel."
    } else {
        "This connection uses plain HTTP. Only download over a network you trust."
    };
    format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Werlist99 file drop</title><body><main><h1>Werlist99 file drop</h1><p>Someone on your local network is sharing <strong>{safe_name}</strong>.</p><p>{message}</p><p><a href=\"{download_url}\" download>Confirm and download</a></p><small>This one-time link expires after ten minutes.</small></main></body></html>"
    )
}

fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn safe_filename(input: &str) -> String {
    let sanitized: String = input
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .take(120)
        .collect();
    if sanitized.is_empty() {
        "shared-file".to_owned()
    } else {
        sanitized
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn landing_page_escapes_untrusted_names_and_requires_a_click() {
        let page = landing_page("<private&name>.txt", "abcd", false);
        assert!(page.contains("&lt;private&amp;name&gt;.txt"));
        assert!(page.contains("/abcd/download"));
        assert!(page.contains("plain HTTP"));
        assert!(!page.contains("<private&name>"));
    }

    #[test]
    fn share_urls_format_ipv4_and_ipv6_hosts_correctly() {
        assert_eq!(
            share_urls(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080, "token"),
            vec!["http://127.0.0.1:8080/token".to_owned()]
        );
        assert_eq!(
            share_urls(IpAddr::V6(std::net::Ipv6Addr::LOCALHOST), 8080, "token"),
            vec!["http://[::1]:8080/token".to_owned()]
        );
    }

    #[test]
    fn routes_are_bound_to_the_unpredictable_token_path() {
        assert_eq!(
            routes("abc123"),
            ("/abc123".to_owned(), "/abc123/download".to_owned())
        );
        assert_eq!(
            safe_filename("../../bad name\r\n.txt"),
            ".._.._bad_name__.txt"
        );
    }

    #[test]
    fn recipient_must_confirm_download_and_token_is_one_use() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let path =
            std::env::temp_dir().join(format!("werlist99-share-test-{}", std::process::id()));
        fs::write(&path, b"private test data").unwrap();
        let server_file = path.clone();
        let server = thread::spawn(move || {
            let mut downloaded = false;
            for _ in 0..3 {
                let (mut stream, _) = listener.accept().unwrap();
                handle_request(
                    &mut stream,
                    &server_file,
                    "notes.txt",
                    "token",
                    &mut downloaded,
                    false,
                )
                .unwrap();
            }
            downloaded
        });
        let mut page_client = TcpStream::connect(address).unwrap();
        page_client
            .write_all(b"GET /token HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut page = Vec::new();
        page_client.read_to_end(&mut page).unwrap();
        assert!(String::from_utf8_lossy(&page).contains("Confirm and download"));

        let mut client = TcpStream::connect(address).unwrap();
        client
            .write_all(b"GET /token/download HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut response = Vec::new();
        client.read_to_end(&mut response).unwrap();
        assert!(String::from_utf8_lossy(&response).contains("private test data"));

        let mut repeated = TcpStream::connect(address).unwrap();
        repeated
            .write_all(b"GET /token/download HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut repeated_response = Vec::new();
        repeated.read_to_end(&mut repeated_response).unwrap();
        assert!(String::from_utf8_lossy(&repeated_response).contains("410 Gone"));
        assert!(server.join().unwrap());
        let _ = fs::remove_file(path);
    }
}
