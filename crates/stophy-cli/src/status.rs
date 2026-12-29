use anyhow::Result;

use crate::{
    api::Api,
    config::Config,
    output::{Output, Page},
    usage,
};

pub async fn run(out: &Output) -> Result<()> {
    let source = Config::load()?.source();
    let answer = usage::read(&Api::connect()?).await?;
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
