use std::{
    fs::{self, File},
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use clap::Args;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use crate::{api::Answer, body, config};

pub const LIMIT: usize = 8_000;
const FOLDER: &str = ".stophy";
pub const PRIVATE: &str = "This is private, so it is not saved. Here is everything.";

#[derive(Args)]
pub struct Output {
    #[arg(
        long,
        global = true,
        display_order = 102,
        help = "Print the API's exact answer"
    )]
    pub json: bool,
    #[arg(
        short = 'o',
        long = "output",
        global = true,
        display_order = 103,
        value_name = "FILE",
        help = "Save everything to a file (- prints everything)"
    )]
    pub file: Option<String>,
}

#[derive(Default)]
pub struct Page {
    pub name: String,
    pub text: String,
    pub short: Option<String>,
    pub pictures: Vec<String>,
    pub unsaved: Option<&'static str>,
}

impl Page {
    pub fn new(command: &str, subject: &str, body: &Value, text: String) -> Self {
        Self {
            name: name(command, subject, body),
            text,
            unsaved: body::private(body).then_some(PRIVATE),
            ..Self::default()
        }
    }
}

impl Output {
    pub fn show(&self, answer: &Answer, page: &Page) -> Result<()> {
        if self.json {
            return match self.path() {
                Some(path) => keep(path, &answer.text),
                None => print(&answer.text),
            };
        }
        let drawn = self.pictures(page)?;
        match self.path().filter(|path| !(drawn && picture(path))) {
            Some(path) => keep(path, &page.text),
            None => self.text(page),
        }
    }

    pub fn place_for_pictures(&self, private: bool) -> Result<()> {
        if private && !self.json && self.path().is_none() {
            bail!("Add -o page.png to say where the screenshot goes. Nothing was sent.");
        }
        Ok(())
    }

    pub fn footer(&self, answer: &Answer, facts: &[String]) {
        if self.json {
            return;
        }
        for warning in answer.body["warnings"].as_array().into_iter().flatten() {
            if let Some(message) = warning["message"].as_str() {
                note(&format!("Note: {message}"));
            }
        }
        let cost = match answer.body.get("cost_usd") {
            Some(Value::Null) => Some("cost unknown".to_owned()),
            Some(cost) => cost.as_f64().map(dollars),
            None => None,
        };
        let line: Vec<_> = facts.iter().cloned().chain(cost).collect();
        if !line.is_empty() {
            note(&format!("[{}]", line.join(" | ")));
        }
    }

    pub fn note(&self, message: &str) {
        if !self.json {
            note(message);
        }
    }

    fn path(&self) -> Option<&Path> {
        self.file
            .as_deref()
            .filter(|file| *file != "-")
            .map(Path::new)
    }

    fn text(&self, page: &Page) -> Result<()> {
        let count = page.text.chars().count();
        if count <= LIMIT || self.file.is_some() || redirected() {
            return print(&page.text);
        }
        if let Some(why) = page.unsaved {
            note(why);
            return print(&page.text);
        }
        let path = Path::new(FOLDER).join(format!("{}.md", page.name));
        if let Err(error) = store(&path, page.text.as_bytes()) {
            note(&format!(
                "Could not save {}: {error:#}. Here is everything.",
                path.display()
            ));
            return print(&page.text);
        }
        let part = page
            .short
            .as_deref()
            .filter(|short| short.chars().count() <= LIMIT)
            .unwrap_or_else(|| start(&page.text));
        print(&format!(
            "{}\n\nShowing {} of {} characters. Full page: {}",
            part.trim_end(),
            thousands(part.chars().count()),
            thousands(count),
            path.display()
        ))
    }

    fn pictures(&self, page: &Page) -> Result<bool> {
        let mut saved = 0;
        for text in &page.pictures {
            let Some(bytes) = text
                .strip_prefix("data:image/png;base64,")
                .and_then(|text| STANDARD.decode(text).ok())
            else {
                continue;
            };
            let folder = Path::new(FOLDER).join(&page.name);
            let base = match self.path() {
                Some(path) => path.to_owned(),
                None if page.unsaved.is_some() => continue,
                None => folder,
            };
            saved += 1;
            let path = numbered(&base, saved);
            store(&path, &bytes)
                .with_context(|| format!("Could not save the screenshot to {}", path.display()))?;
            note(&format!("Screenshot: {}", path.display()));
        }
        Ok(saved > 0)
    }
}

fn numbered(base: &Path, at: usize) -> PathBuf {
    if at == 1 {
        return base.with_extension("png");
    }
    let stem = base.file_stem().unwrap_or_default().to_string_lossy();
    base.with_file_name(format!("{stem}-{at}.png"))
}

fn picture(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ending| ending.eq_ignore_ascii_case("png"))
}

fn keep(path: &Path, text: &str) -> Result<()> {
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(path, line(text)));
    if let Err(error) = written {
        note("Could not save the file. Here is everything.");
        print(text)?;
        return Err(error).with_context(|| format!("Could not save {}", path.display()));
    }
    note(&format!(
        "Saved {} characters to {}",
        thousands(text.chars().count()),
        path.display()
    ));
    Ok(())
}

fn store(path: &Path, bytes: &[u8]) -> Result<()> {
    let folder = match path.parent() {
        Some(folder) if folder != Path::new("") => folder,
        _ => Path::new("."),
    };
    if folder == Path::new(FOLDER) {
        if folder.is_symlink() {
            bail!("{FOLDER} is a link to another place");
        }
        fs::create_dir_all(folder)?;
        if let Ok(mut ignore) = File::create_new(folder.join(".gitignore")) {
            ignore.write_all(b"*\n")?;
        }
    }
    fs::create_dir_all(folder)?;
    let mut file = NamedTempFile::new_in(folder)?;
    file.write_all(bytes)?;
    file.persist(path)?;
    Ok(())
}

fn start(text: &str) -> &str {
    let end = text
        .char_indices()
        .nth(LIMIT)
        .map_or(text.len(), |(at, _)| at);
    let part = &text[..end];
    match part.rfind('\n') {
        Some(at) if at > end / 2 => &part[..at],
        _ => part,
    }
}

#[cfg(unix)]
fn redirected() -> bool {
    use std::os::{
        fd::{AsFd, BorrowedFd},
        unix::fs::MetadataExt,
    };
    let about = |stream: BorrowedFd<'_>| {
        let file = File::from(stream.try_clone_to_owned()?);
        file.metadata()
    };
    let Ok(out) = about(io::stdout().as_fd()) else {
        return false;
    };
    let shared = about(io::stderr().as_fd())
        .is_ok_and(|errors| (errors.dev(), errors.ino()) == (out.dev(), out.ino()));
    out.is_file() && !(shared && config::agent().is_some())
}

#[cfg(windows)]
fn redirected() -> bool {
    use std::os::windows::io::AsHandle;
    io::stdout()
        .as_handle()
        .try_clone_to_owned()
        .and_then(|handle| File::from(handle).metadata())
        .is_ok_and(|about| about.is_file())
}

fn line(text: &str) -> String {
    let end = if text.is_empty() || text.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{text}{end}")
}

fn safe(text: &str, terminal: bool) -> String {
    let hidden = |ch: char| {
        (ch.is_control() && !matches!(ch, '\n' | '\t'))
            || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    if terminal {
        text.replace(hidden, "")
    } else {
        text.to_owned()
    }
}

pub fn print(text: &str) -> Result<()> {
    let mut out = io::stdout();
    let text = safe(&line(text), out.is_terminal());
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            Err(error).context("Could not print the answer")
        }
        _ => Ok(()),
    }
}

pub fn note(message: &str) {
    let mut out = io::stderr();
    let text = safe(&line(message), out.is_terminal());
    let _ = out.write_all(text.as_bytes());
}

pub fn dollars(amount: f64) -> String {
    format!("${amount}")
}

pub fn thousands(count: usize) -> String {
    let digits = count.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub fn count(items: usize, one: &str) -> String {
    let end = if items == 1 { "" } else { "s" };
    format!("{} {one}{end}", thousands(items))
}

fn name(command: &str, subject: &str, body: &Value) -> String {
    let subject = subject
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.");
    let words: Vec<_> = subject
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let words: String = words.join("-").chars().take(50).collect();
    let digest = Sha256::digest(format!("{command}{subject}{body}"));
    let mark: String = digest
        .iter()
        .take(3)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{command}-{}-{mark}", words.to_lowercase())
}
