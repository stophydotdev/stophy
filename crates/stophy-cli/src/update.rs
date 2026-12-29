use std::{
    env, fs,
    io::{self, IsTerminal},
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};

use anyhow::Result;
use reqwest::header::HeaderMap;
use semver::Version;
use serde_json::{Value, json};

use crate::{api, config, output::note};

pub const COMMAND: &str = "__stophy-update-check";
const EVERY: Duration = Duration::from_secs(20 * 3_600);

fn file() -> PathBuf {
    config::directory().join("update.json")
}

fn fresh() -> bool {
    fs::metadata(file())
        .and_then(|about| about.modified())
        .is_ok_and(|at| at.elapsed().is_ok_and(|age| age < EVERY))
}

fn newer() -> Option<String> {
    let kept: Value = serde_json::from_slice(&fs::read(file()).ok()?).ok()?;
    let version = kept["version"].as_str()?;
    let latest = Version::parse(version).ok()?;
    let current = Version::parse(env!("CARGO_PKG_VERSION")).ok()?;
    (latest > current).then(|| version.to_owned())
}

pub fn notice() {
    let off = env::var("STOPHY_NO_UPDATE_CHECK")
        .is_ok_and(|value| matches!(value.as_str(), "1" | "true"));
    if off || config::agent().is_some() || !io::stdout().is_terminal() {
        return;
    }
    if let Some(version) = newer() {
        note(&format!(
            "Stophy {version} is out. Update with your package manager."
        ));
    }
    if !fresh()
        && let Ok(program) = env::current_exe()
    {
        let _ = Command::new(program)
            .arg(COMMAND)
            .env_remove("STOPHY_API_KEY")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

pub async fn refresh() -> Result<()> {
    if fresh() {
        return Ok(());
    }
    let latest = async {
        api::http(HeaderMap::new())?
            .get("https://registry.npmjs.org/@stophy%2fcli/latest")
            .timeout(Duration::from_secs(3))
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await
            .map_err(anyhow::Error::from)
    };
    let latest = latest.await.unwrap_or_default();
    config::write(&file(), &json!({ "version": latest["version"] }))
}
