use std::{
    env,
    io::{self, IsTerminal, Read},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow, bail};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use clap::Args;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::time::{Instant, sleep};

use crate::{
    api::{self, Api, Refused},
    config::{self, Config, Pending},
    output::note,
    usage,
};

const AGENT_WAIT: Duration = Duration::from_secs(90);

#[derive(Args)]
pub struct Login {
    #[arg(long, help = "Type or pipe in a key you already have")]
    api_key: bool,
    #[arg(long, hide = true)]
    browser: bool,
}

impl Login {
    pub async fn run(self) -> Result<()> {
        if self.api_key {
            store(&typed()?)?;
        } else if self.browser || !signed_in().await? {
            approved(self.browser).await?;
        } else {
            note("You are already signed in. To use another key, run `stophy logout` first.");
            return Ok(());
        }
        note("Signed in. Try `stophy search \"latest bun release\"`.");
        if config::env_key().is_some() {
            note("STOPHY_API_KEY is set, and it is used instead of the saved key.");
        }
        Ok(())
    }
}

pub async fn signed_in() -> Result<bool> {
    let config = Config::load()?;
    let Some(key) = config.key() else {
        return Ok(false);
    };
    match usage::read(&Api::with(&config.origin(), Some(&key))?).await {
        Err(error)
            if error
                .downcast_ref::<Refused>()
                .is_some_and(|refused| refused.status == 401) =>
        {
            Ok(false)
        }
        _ => Ok(true),
    }
}

fn typed() -> Result<String> {
    if io::stdin().is_terminal() {
        return Ok(rpassword::prompt_password("Paste your Stophy API key: ")?);
    }
    let mut key = String::new();
    io::stdin().read_to_string(&mut key)?;
    Ok(key)
}

fn store(key: &str) -> Result<()> {
    let key = key.trim();
    if !key.starts_with("st_") || key.len() < 10 {
        bail!("This is not a Stophy key. Keys start with st_.");
    }
    let origin = Config::load()?.origin();
    api::origin(&origin)?;
    Config::edit(|stored| {
        stored.api_key = Some(key.to_owned());
        stored.base_url = Some(origin);
        stored.pending_login = None;
    })
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

pub async fn approved(browser: bool) -> Result<()> {
    let config = Config::load()?;
    let origin = config.origin();
    let api = Api::with(&origin, None)?;
    let waiting = config
        .pending_login
        .filter(|login| login.origin == origin && login.expires_at > now());
    let resumed = waiting.is_some();
    let login = match waiting {
        Some(login) => login,
        None => started(&api, origin).await?,
    };
    note(&format!(
        "Open this page and approve the key:\n{}\nYour code: {}",
        login.url, login.code
    ));
    let person = io::stdin().is_terminal() && config::agent().is_none();
    let quiet = env::var("NO_OPEN_BROWSER").is_ok_and(|value| value == "1");
    if (person || browser) && !resumed && !quiet && api::origin(&login.url).is_ok() {
        let _ = open::that_detached(&login.url);
    }
    let left = Duration::from_secs(login.expires_at.saturating_sub(now()));
    let until = Instant::now() + if person { left } else { left.min(AGENT_WAIT) };
    if !resumed {
        sleep(Duration::from_secs(login.interval)).await;
    }
    loop {
        if let Some(key) = asked(&api, &login).await? {
            return store(&key);
        }
        if Instant::now() >= until {
            bail!("Nobody approved it yet. Approve it, then run `stophy login` again.");
        }
        sleep(Duration::from_secs(login.interval)).await;
    }
}

async fn started(api: &Api, origin: String) -> Result<Pending> {
    let mut random = [0; 32];
    getrandom::fill(&mut random).map_err(|_| anyhow!("Could not make a login code."))?;
    let verifier = URL_SAFE_NO_PAD.encode(random);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(&verifier));
    let answer = api
        .post(
            &["agent", "handoff"],
            &json!({ "code_challenge": challenge }),
        )
        .await?;
    let text = |name: &str| {
        answer.data()[name]
            .as_str()
            .map(str::to_owned)
            .with_context(|| format!("The API sent no {name}."))
    };
    let login = Pending {
        origin,
        verifier,
        secret: text("device_secret")?,
        code: text("code")?,
        url: text("verification_uri")?,
        expires_at: now() + answer.data()["expires_in"].as_u64().unwrap_or(600),
        interval: answer.data()["interval"].as_u64().unwrap_or(5).max(1),
    };
    Config::edit(|stored| stored.pending_login = Some(login.clone()))?;
    Ok(login)
}

async fn asked(api: &Api, login: &Pending) -> Result<Option<String>> {
    let body = json!({ "device_secret": login.secret, "code_verifier": login.verifier });
    let answer = match api.post(&["agent", "status"], &body).await {
        Ok(answer) => answer,
        Err(error) => {
            let final_answer = error
                .downcast_ref::<Refused>()
                .is_some_and(|refused| refused.status < 500 && refused.status != 429);
            return if final_answer { Err(error) } else { Ok(None) };
        }
    };
    match answer.data()["status"].as_str() {
        Some("pending") => return Ok(None),
        Some("complete") => {
            let key = answer.data()["api_key"].as_str();
            return Ok(Some(key.context("The API sent no key.")?.to_owned()));
        }
        _ => {}
    }
    Config::edit(|stored| stored.pending_login = None)?;
    let why = match &answer.data()["status"] {
        Value::String(status) => status.clone(),
        _ => "unknown".to_owned(),
    };
    bail!("The login did not go through ({why}). Run `stophy login` to try again.")
}
