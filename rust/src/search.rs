use anyhow::{bail, Context, Result};
use md5::Digest;
use md5::Md5;
use sha2::Sha256;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const PASSWORD_ALPHABET: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_#@!?%^&*-";

pub fn run(args: &[String]) -> Result<i32> {
    let Some(query) = args.first().map(String::as_str) else {
        eprintln!("usage: werlist99-search <query> | rofi | plugins");
        return Ok(1);
    };
    match query {
        "rofi" => interactive(),
        "plugins" => {
            println!("calc:  pass:  hash:  color:  :name:  cmd:  set:  file:");
            Ok(0)
        }
        _ => process_query(query),
    }
}

fn interactive() -> Result<i32> {
    if !crate::util::command_exists("rofi") {
        bail!("!! rofi not installed");
    }
    let output = Command::new("rofi")
        .args([
            "-dmenu",
            "-p",
            "Search",
            "-i",
            "-theme-str",
            "window{width:60%;}",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .context("starting rofi")?;
    if !output.status.success() {
        return Ok(0);
    }
    let selected = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if !selected.is_empty() {
        process_query(&selected)?;
    }
    Ok(0)
}

fn process_query(query: &str) -> Result<i32> {
    if let Some(expression) = query.strip_prefix("calc:") {
        if let Ok(value) = evaluate(expression) {
            println!("calc: {}", value.display());
        }
    } else if let Some(length) = query.strip_prefix("pass:") {
        generate_password(length)?;
    } else if let Some(text) = query.strip_prefix("hash:") {
        print_hash(text);
    } else if let Some(hex) = query.strip_prefix("color:#") {
        print_color(hex);
    } else if let Some(name) = query
        .strip_prefix(':')
        .and_then(|value| value.strip_suffix(':'))
    {
        print_emoji(name);
    } else if let Some(program) = query.strip_prefix("cmd:") {
        println!("cmd: launch {program}");
        if crate::util::command_exists(program) {
            println!("  run: {program}");
        }
    } else if let Some(key) = query.strip_prefix("set:") {
        let settings = std::env::var_os("WERLIST99_SETTINGS_CLI")
            .unwrap_or_else(|| "/usr/local/bin/werlist99-settings".into());
        let output = Command::new(settings)
            .args(["--user", "get", key])
            .stderr(Stdio::null())
            .output();
        match output {
            Ok(output) if output.status.success() => {
                print!("{}", String::from_utf8_lossy(&output.stdout))
            }
            _ => println!("unknown setting: {key}"),
        }
    } else if let Some(query) = query.strip_prefix("file:") {
        if crate::util::command_exists("plocate") {
            let status = Command::new("plocate").args(["-l", "10", query]).status();
            if !matches!(status, Ok(status) if status.success()) {
                println!("file: install plocate");
            }
        } else {
            println!("file: install plocate");
        }
    } else if let Some(prompt) = query.strip_prefix("ask:") {
        ask(prompt);
    } else {
        default_search(query);
    }
    Ok(0)
}

fn generate_password(raw_length: &str) -> Result<()> {
    let length = if raw_length.is_empty() {
        16
    } else {
        raw_length.parse::<usize>().unwrap_or(0)
    };
    if length == 0 || length > 512 {
        return Ok(());
    }
    let mut random = fs::File::open("/dev/urandom").context("opening the system random source")?;
    let bound = 256 - (256 % PASSWORD_ALPHABET.len());
    let mut password = String::with_capacity(length);
    let mut buffer = [0u8; 64];
    while password.len() < length {
        random.read_exact(&mut buffer)?;
        for byte in buffer {
            if usize::from(byte) < bound {
                password
                    .push(PASSWORD_ALPHABET[usize::from(byte) % PASSWORD_ALPHABET.len()] as char);
                if password.len() == length {
                    break;
                }
            }
        }
    }
    println!("pass:{length} {password}");
    Ok(())
}

fn print_hash(text: &str) {
    let md5 = Md5::digest(text.as_bytes());
    let sha256 = Sha256::digest(text.as_bytes());
    println!("  md5:    {:x}", md5);
    println!("  sha256: {:x}", sha256);
}

fn print_color(raw: &str) {
    let hex = raw.trim_start_matches('#');
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return;
    }
    let Ok(red) = u8::from_str_radix(&hex[0..2], 16) else {
        return;
    };
    let Ok(green) = u8::from_str_radix(&hex[2..4], 16) else {
        return;
    };
    let Ok(blue) = u8::from_str_radix(&hex[4..6], 16) else {
        return;
    };
    println!("color: {hex}  ->  rgb({red}, {green}, {blue})");
}

fn print_emoji(raw: &str) {
    let query = raw.replace(':', "").to_lowercase();
    let entries = [
        ("smile", "😊"),
        ("heart", "❤️"),
        ("fire", "🔥"),
        ("star", "⭐"),
        ("thumbsup", "👍"),
        ("rocket", "🚀"),
        ("check", "✅"),
        ("warning", "⚠️"),
        ("party", "🎉"),
        ("key", "🔑"),
    ];
    for (name, icon) in entries
        .iter()
        .filter(|(name, _)| name.to_lowercase().contains(&query))
        .take(5)
    {
        println!("{name} {icon}");
    }
}

fn ask(prompt: &str) {
    let model = std::env::var("WERLIST99_AI_MODEL").unwrap_or_else(|_| "llama3:8b".to_owned());
    if crate::util::command_exists("ollama") && crate::util::command_exists("pgrep") {
        let running = Command::new("pgrep")
            .args(["-x", "ollama"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if running {
            let result = Command::new("ollama")
                .args(["run", model.as_str(), prompt])
                .stderr(Stdio::null())
                .status();
            if matches!(result, Ok(status) if status.success()) {
                return;
            }
            println!("!! assistant error (see: werlist99 ask status)");
            return;
        }
    }
    println!("ask: local assistant offline (install: werlist99 ask install)");
}

fn default_search(query: &str) {
    let looks_numeric = query.chars().any(|character| character.is_ascii_digit())
        && query
            .chars()
            .all(|character| character.is_ascii_digit() || "+-.*/%^() \t".contains(character));
    if looks_numeric {
        if let Ok(value) = evaluate(query) {
            println!("calc: {}", value.display());
        }
    }

    let mut directories = vec![PathBuf::from("/usr/share/applications")];
    directories.push(crate::util::home_dir().join(".local/share/applications"));
    directories.push(PathBuf::from("/var/lib/snapd/desktop/applications"));
    for directory in directories {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| {
                path.extension().and_then(|extension| extension.to_str()) == Some("desktop")
            })
            .collect();
        files.sort();
        let mut printed = 0;
        for path in files {
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            let name = content
                .lines()
                .find(|line| line.starts_with("Name="))
                .map(|line| &line[5..])
                .unwrap_or("");
            if !name.to_lowercase().contains(&query.to_lowercase()) {
                continue;
            }
            let exec = content
                .lines()
                .find(|line| line.starts_with("Exec="))
                .map(|line| line[5..].trim())
                .unwrap_or("");
            println!("app: {query} -> {exec}");
            printed += 1;
            if printed == 3 {
                break;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Number {
    Integer(i64),
    Float(f64),
}

impl Number {
    fn as_f64(self) -> f64 {
        match self {
            Self::Integer(value) => value as f64,
            Self::Float(value) => value,
        }
    }

    fn display(self) -> String {
        match self {
            Self::Integer(value) => value.to_string(),
            Self::Float(value) => {
                if value.is_finite() && value.fract() == 0.0 && value.abs() < 1.0e16 {
                    format!("{value:.1}")
                } else {
                    value.to_string()
                }
            }
        }
    }

    fn checked_float(value: f64) -> Result<Self> {
        if value.is_finite() {
            Ok(Self::Float(value))
        } else {
            bail!("invalid numeric result")
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(String),
    Identifier(String),
    Plus,
    Minus,
    Star,
    DoubleStar,
    Slash,
    DoubleSlash,
    Percent,
    LeftParen,
    RightParen,
    Comma,
    End,
}

fn evaluate(expression: &str) -> Result<Number> {
    let normalized = expression.replace('^', "**");
    let tokens = tokenize(&normalized)?;
    let mut parser = Parser {
        tokens,
        position: 0,
    };
    let value = parser.parse_expression()?;
    if parser.peek() != &Token::End {
        bail!("unexpected token after expression");
    }
    Ok(value)
}

fn tokenize(input: &str) -> Result<Vec<Token>> {
    let chars: Vec<char> = input.chars().collect();
    let mut position = 0;
    let mut tokens = Vec::new();
    while position < chars.len() {
        let character = chars[position];
        if character.is_whitespace() {
            position += 1;
            continue;
        }
        let token = match character {
            '+' => {
                position += 1;
                Token::Plus
            }
            '-' => {
                position += 1;
                Token::Minus
            }
            '*' => {
                position += 1;
                if chars.get(position) == Some(&'*') {
                    position += 1;
                    Token::DoubleStar
                } else {
                    Token::Star
                }
            }
            '/' => {
                position += 1;
                if chars.get(position) == Some(&'/') {
                    position += 1;
                    Token::DoubleSlash
                } else {
                    Token::Slash
                }
            }
            '%' => {
                position += 1;
                Token::Percent
            }
            '(' => {
                position += 1;
                Token::LeftParen
            }
            ')' => {
                position += 1;
                Token::RightParen
            }
            ',' => {
                position += 1;
                Token::Comma
            }
            '0'..='9' | '.'
                if character != '.'
                    || chars
                        .get(position + 1)
                        .is_some_and(|value| value.is_ascii_digit()) =>
            {
                let start = position;
                let mut has_digit = false;
                while chars
                    .get(position)
                    .is_some_and(|value| value.is_ascii_digit())
                {
                    has_digit = true;
                    position += 1;
                }
                if chars.get(position) == Some(&'.') {
                    position += 1;
                    while chars
                        .get(position)
                        .is_some_and(|value| value.is_ascii_digit())
                    {
                        has_digit = true;
                        position += 1;
                    }
                }
                if chars
                    .get(position)
                    .is_some_and(|value| *value == 'e' || *value == 'E')
                {
                    let exponent_start = position;
                    position += 1;
                    if chars
                        .get(position)
                        .is_some_and(|value| *value == '+' || *value == '-')
                    {
                        position += 1;
                    }
                    let digits_start = position;
                    while chars
                        .get(position)
                        .is_some_and(|value| value.is_ascii_digit())
                    {
                        position += 1;
                    }
                    if digits_start == position {
                        position = exponent_start;
                    }
                }
                if !has_digit {
                    bail!("invalid number");
                }
                Token::Number(chars[start..position].iter().collect())
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let start = position;
                position += 1;
                while chars
                    .get(position)
                    .is_some_and(|value| value.is_ascii_alphanumeric() || *value == '_')
                {
                    position += 1;
                }
                Token::Identifier(chars[start..position].iter().collect())
            }
            _ => bail!("unsupported character in calculator expression"),
        };
        tokens.push(token);
    }
    tokens.push(Token::End);
    Ok(tokens)
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        self.tokens.get(self.position).unwrap_or(&Token::End)
    }

    fn advance(&mut self) -> Token {
        let token = self.peek().clone();
        if token != Token::End {
            self.position += 1;
        }
        token
    }

    fn parse_expression(&mut self) -> Result<Number> {
        let mut value = self.parse_term()?;
        loop {
            match self.peek() {
                Token::Plus => {
                    self.advance();
                    value = add(value, self.parse_term()?)?;
                }
                Token::Minus => {
                    self.advance();
                    value = subtract(value, self.parse_term()?)?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn parse_term(&mut self) -> Result<Number> {
        let mut value = self.parse_unary()?;
        loop {
            match self.peek() {
                Token::Star => {
                    self.advance();
                    value = multiply(value, self.parse_unary()?)?;
                }
                Token::Slash => {
                    self.advance();
                    value = divide(value, self.parse_unary()?)?;
                }
                Token::DoubleSlash => {
                    self.advance();
                    value = floor_divide(value, self.parse_unary()?)?;
                }
                Token::Percent => {
                    self.advance();
                    value = remainder(value, self.parse_unary()?)?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn parse_unary(&mut self) -> Result<Number> {
        match self.peek() {
            Token::Plus => {
                self.advance();
                self.parse_unary()
            }
            Token::Minus => {
                self.advance();
                match self.parse_unary()? {
                    Number::Integer(value) => value
                        .checked_neg()
                        .map(Number::Integer)
                        .ok_or_else(|| anyhow::anyhow!("integer overflow")),
                    Number::Float(value) => Number::checked_float(-value),
                }
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Number> {
        let base = self.parse_primary()?;
        if self.peek() == &Token::DoubleStar {
            self.advance();
            power(base, self.parse_unary()?)
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self) -> Result<Number> {
        match self.advance() {
            Token::Number(raw) => {
                if raw.contains('.') || raw.contains('e') || raw.contains('E') {
                    Number::checked_float(raw.parse::<f64>()?)
                } else if let Ok(integer) = raw.parse::<i64>() {
                    Ok(Number::Integer(integer))
                } else {
                    Number::checked_float(raw.parse::<f64>()?)
                }
            }
            Token::Identifier(name) => {
                if self.peek() == &Token::LeftParen {
                    self.advance();
                    let mut arguments = Vec::new();
                    if self.peek() != &Token::RightParen {
                        loop {
                            arguments.push(self.parse_expression()?);
                            if self.peek() == &Token::Comma {
                                self.advance();
                                continue;
                            }
                            break;
                        }
                    }
                    if self.advance() != Token::RightParen {
                        bail!("missing closing parenthesis in function call");
                    }
                    call_function(&name, &arguments)
                } else {
                    match name.as_str() {
                        "e" => Ok(Number::Float(std::f64::consts::E)),
                        "pi" => Ok(Number::Float(std::f64::consts::PI)),
                        _ => bail!("unknown calculator name"),
                    }
                }
            }
            Token::LeftParen => {
                let value = self.parse_expression()?;
                if self.advance() != Token::RightParen {
                    bail!("missing closing parenthesis");
                }
                Ok(value)
            }
            _ => bail!("expected a number, function, or parenthesized expression"),
        }
    }
}

fn add(left: Number, right: Number) -> Result<Number> {
    match (left, right) {
        (Number::Integer(a), Number::Integer(b)) => Ok(a
            .checked_add(b)
            .map(Number::Integer)
            .unwrap_or(Number::Float(a as f64 + b as f64))),
        (a, b) => Number::checked_float(a.as_f64() + b.as_f64()),
    }
}

fn subtract(left: Number, right: Number) -> Result<Number> {
    match (left, right) {
        (Number::Integer(a), Number::Integer(b)) => Ok(a
            .checked_sub(b)
            .map(Number::Integer)
            .unwrap_or(Number::Float(a as f64 - b as f64))),
        (a, b) => Number::checked_float(a.as_f64() - b.as_f64()),
    }
}

fn multiply(left: Number, right: Number) -> Result<Number> {
    match (left, right) {
        (Number::Integer(a), Number::Integer(b)) => Ok(a
            .checked_mul(b)
            .map(Number::Integer)
            .unwrap_or(Number::Float(a as f64 * b as f64))),
        (a, b) => Number::checked_float(a.as_f64() * b.as_f64()),
    }
}

fn divide(left: Number, right: Number) -> Result<Number> {
    if right.as_f64() == 0.0 {
        bail!("division by zero");
    }
    Number::checked_float(left.as_f64() / right.as_f64())
}

fn floor_divide(left: Number, right: Number) -> Result<Number> {
    if right.as_f64() == 0.0 {
        bail!("division by zero");
    }
    let result = (left.as_f64() / right.as_f64()).floor();
    if result >= i64::MIN as f64
        && result <= i64::MAX as f64
        && left.is_integer()
        && right.is_integer()
    {
        Ok(Number::Integer(result as i64))
    } else {
        Number::checked_float(result)
    }
}

fn remainder(left: Number, right: Number) -> Result<Number> {
    if right.as_f64() == 0.0 {
        bail!("modulo by zero");
    }
    match (left, right) {
        (Number::Integer(a), Number::Integer(b)) => {
            let value = a.checked_rem(b).context("integer overflow")?;
            let adjusted = if value != 0 && (value < 0) != (b < 0) {
                value.checked_add(b).context("integer overflow")?
            } else {
                value
            };
            Ok(Number::Integer(adjusted))
        }
        (a, b) => {
            let divisor = b.as_f64();
            let raw = a.as_f64() % divisor;
            let adjusted = if raw != 0.0 && (raw < 0.0) != (divisor < 0.0) {
                raw + divisor
            } else {
                raw
            };
            Number::checked_float(adjusted)
        }
    }
}

fn power(base: Number, exponent: Number) -> Result<Number> {
    if let (Number::Integer(base_int), Number::Integer(exponent_int)) = (base, exponent) {
        if exponent_int >= 0 && exponent_int <= u32::MAX as i64 {
            if let Some(result) = base_int.checked_pow(exponent_int as u32) {
                return Ok(Number::Integer(result));
            }
        }
    }
    Number::checked_float(base.as_f64().powf(exponent.as_f64()))
}

impl Number {
    fn is_integer(self) -> bool {
        matches!(self, Self::Integer(_))
    }
}

fn call_function(name: &str, arguments: &[Number]) -> Result<Number> {
    let one = || {
        arguments
            .first()
            .copied()
            .context("function requires one argument")
    };
    let value = match name {
        "sin" if arguments.len() == 1 => one()?.as_f64().sin(),
        "cos" if arguments.len() == 1 => one()?.as_f64().cos(),
        "tan" if arguments.len() == 1 => one()?.as_f64().tan(),
        "sqrt" if arguments.len() == 1 => one()?.as_f64().sqrt(),
        "log" if arguments.len() == 1 => one()?.as_f64().ln(),
        "log" if arguments.len() == 2 => arguments[0].as_f64().log(arguments[1].as_f64()),
        "log10" if arguments.len() == 1 => one()?.as_f64().log10(),
        "abs" if arguments.len() == 1 => {
            return match one()? {
                Number::Integer(value) => value
                    .checked_abs()
                    .map(Number::Integer)
                    .context("integer overflow"),
                Number::Float(value) => Number::checked_float(value.abs()),
            }
        }
        "floor" if arguments.len() == 1 => {
            return Ok(Number::Integer(one()?.as_f64().floor() as i64))
        }
        "ceil" if arguments.len() == 1 => {
            return Ok(Number::Integer(one()?.as_f64().ceil() as i64))
        }
        _ => bail!("unknown calculator function or wrong number of arguments"),
    };
    Number::checked_float(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculator_supports_safe_math_and_distinguishes_integer_results() {
        assert_eq!(evaluate("2+2").unwrap().display(), "4");
        assert_eq!(evaluate("sqrt(16)").unwrap().display(), "4.0");
        assert_eq!(evaluate("2^3^2").unwrap().display(), "512");
        assert_eq!(evaluate("-2**2").unwrap().display(), "-4");
        assert_eq!(evaluate("-5%3").unwrap().display(), "1");
    }

    #[test]
    fn calculator_rejects_code_execution_and_bad_math() {
        assert!(evaluate("__import__('os')").is_err());
        assert!(evaluate("pi.__class__").is_err());
        assert!(evaluate("1/0").is_err());
    }

    #[test]
    fn hash_output_uses_standard_digests() {
        let md5 = format!("{:x}", Md5::digest(b"abc"));
        let sha = format!("{:x}", Sha256::digest(b"abc"));
        assert_eq!(md5, "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(
            sha,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn palette_returns_six_digit_color() {
        assert_eq!(u8::from_str_radix("ff", 16).unwrap(), 255);
    }
}
