use anyhow::{Context, Result};

use crate::{
    api::{Api, Refused},
    config::Config,
    output::note,
};

const KEYS: &str = "https://stophy.dev/dashboard/api-keys";

pub async fn run() -> Result<()> {
    let config = Config::load()?;
    if let Some(key) = &config.api_key {
        let saved_for = Config {
            base_url: Some(config.stored_origin().to_owned()),
            ..Config::default()
        };
        let revoked = revoke(&Api::with(&saved_for, Some(key))?).await;
        Config::edit(|stored| {
            if stored.api_key == config.api_key {
                stored.api_key = None;
            }
        })?;
        match revoked {
            Ok(()) => note("Signed out. The key no longer works."),
            Err(_) => note(&format!(
                "Signed out here. The key itself may still work. Delete it at {KEYS}."
            )),
        }
    } else {
        note("There is no saved key.");
    }
    if Config::load()?.key().is_some() {
        note("STOPHY_API_KEY is still set.");
    }
    Ok(())
}

async fn revoke(api: &Api) -> Result<()> {
    let refused = |error: &anyhow::Error| {
        error
            .downcast_ref::<Refused>()
            .is_some_and(|refused| refused.status == 401)
    };
    let me = match api.get(&["me"], &[]).await {
        Err(error) if refused(&error) => return Ok(()),
        me => me?,
    };
    let id = me.data()["key"]["id"]
        .as_str()
        .context("The API did not say which key this is.")?;
    api.delete(&["keys", id]).await?;
    Ok(())
}
