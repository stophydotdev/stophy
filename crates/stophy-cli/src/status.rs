use anyhow::Result;
use serde_json::json;

use crate::{
    api::{Answer, Api, Refused},
    config::Config,
    output::{Output, Page},
    usage,
};

pub async fn run(out: &Output) -> Result<()> {
    let source = Config::load()?.source();
    let answer = match usage::read(&Api::connect()?).await {
        Err(error) if limited(&error) => {
            let body = json!({ "balance_usd": null });
            Answer {
                text: body.to_string(),
                body,
            }
        }
        answer => answer?,
    };
    let text = format!(
        "Stophy {}\nKey: {source}\n{}",
        env!("CARGO_PKG_VERSION"),
        usage::balance(&answer)
    );
    let page = Page {
        text,
        ..Page::default()
    };
    out.show(&answer, &page)
}

fn limited(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<Refused>()
        .is_some_and(|refused| refused.code == "forbidden")
}
