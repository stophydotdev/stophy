use std::{
    env, fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tempfile::NamedTempFile;

use crate::api;

const ORIGIN: &str = "https://api.stophy.dev";

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pending {
    pub origin: String,
    pub verifier: String,
    pub secret: String,
    pub code: String,
    pub url: String,
    pub expires_at: u64,
    pub interval: u64,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_login: Option<Pending>,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

pub fn directory() -> PathBuf {
    let home = env::home_dir().unwrap_or_else(|| PathBuf::from("."));
    if cfg!(target_os = "macos") {
        home.join("Library/Preferences/stophy")
    } else if cfg!(windows) {
        env::var_os("APPDATA")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData/Roaming"))
            .join("stophy/Config")
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
            .join("stophy")
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = directory().join("config.json");
        let issue = || format!("Failed to read config at {}.", path.display());
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error).with_context(issue),
        };
        let mut config: Self =
            serde_json::from_slice(&bytes).map_err(|_| anyhow::anyhow!(issue()))?;
        config.api_key = clean(config.api_key.as_deref());
        config.base_url = clean(config.base_url.as_deref());
        Ok(config)
    }

    pub fn edit(change: impl FnOnce(&mut Self)) -> Result<()> {
        let dir = directory();
        let path = dir.join("config.json");
        let issue = || {
            format!(
                "Can't save to {}. Make the config writable or set STOPHY_API_KEY.",
                path.display()
            )
        };
        fs::create_dir_all(&dir).with_context(issue)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(dir.join("config.lock"))
            .with_context(issue)?;
        lock.lock().with_context(issue)?;
        let mut config = Self::load()?;
        change(&mut config);
        write(&path, &config).with_context(issue)
    }

    pub fn origin(&self) -> String {
        clean(env::var("STOPHY_BASE_URL").ok().as_deref())
            .as_deref()
            .unwrap_or_else(|| self.stored_origin())
            .trim_end_matches('/')
            .to_owned()
    }

    pub fn stored_origin(&self) -> &str {
        self.base_url.as_deref().unwrap_or(ORIGIN)
    }

    pub fn source(&self) -> &'static str {
        if env_key().is_some() {
            "from STOPHY_API_KEY"
        } else {
            "saved by `stophy login`"
        }
    }

    pub fn key(&self) -> Option<String> {
        env_key().or_else(|| self.stored_key_for(&self.origin()).map(str::to_owned))
    }

    fn stored_key_for(&self, target: &str) -> Option<&str> {
        self.api_key
            .as_deref()
            .filter(|_| same_origin(self.stored_origin(), target))
    }
}

fn same_origin(left: &str, right: &str) -> bool {
    api::origin(left)
        .ok()
        .zip(api::origin(right).ok())
        .is_some_and(|(left, right)| left.origin() == right.origin())
}

pub fn write(path: &Path, value: &impl Serialize) -> Result<()> {
    let dir = path
        .parent()
        .context("The file needs a parent directory.")?;
    fs::create_dir_all(dir)?;
    let mut file = NamedTempFile::new_in(dir)?;
    serde_json::to_writer(file.as_file_mut(), value)?;
    file.as_file_mut().write_all(b"\n")?;
    file.as_file_mut().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

fn clean(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

pub fn env_key() -> Option<String> {
    clean(env::var("STOPHY_API_KEY").ok().as_deref())
}

pub fn agent() -> Option<String> {
    fn label(name: &str) -> Option<String> {
        env::var(name).ok().filter(|name| {
            !name.is_empty()
                && name.len() <= 64
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte))
        })
    }
    label("STOPHY_AGENT")
        .or_else(|| {
            [
                ("claude-code", &["CLAUDECODE"][..]),
                ("codex", &["CODEX_SANDBOX", "CODEX_CI", "CODEX_THREAD_ID"]),
                ("cursor", &["CURSOR_AGENT"]),
                ("gemini-cli", &["GEMINI_CLI"]),
                ("opencode", &["OPENCODE_CLIENT", "OPENCODE"]),
            ]
            .into_iter()
            .find(|(_, signals)| {
                signals
                    .iter()
                    .any(|signal| env::var_os(signal).is_some_and(|value| !value.is_empty()))
            })
            .map(|(name, _)| name.to_owned())
        })
        .or_else(|| label("AI_AGENT"))
}

#[test]
fn saved_key_stays_on_its_origin() -> Result<()> {
    let config: Config = serde_json::from_str(r#"{"apiKey":"fixture"}"#)?;
    assert_eq!(config.stored_key_for(ORIGIN), Some("fixture"));
    assert_eq!(config.stored_key_for("https://other.example"), None);
    Ok(())
}
