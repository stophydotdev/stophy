use anyhow::Result;

use crate::{
    api::{Api, Refused},
    config::Config,
    output::{Output, Page, print},
    usage,
};

pub async fn run(out: &Output) -> Result<()> {
    let source = Config::load()?.source();
    let shown = |balance: &str| {
        let version = env!("CARGO_PKG_VERSION");
        format!("Stophy {version}\nKey: {source}\n{balance}")
    };
    let answer = match usage::read(&Api::connect()?).await {
        Err(error) if !out.json && limited(&error) => {
            return print(&shown("Balance: unknown. This key can't read it."));
        }
        answer => answer?,
    };
    let text = shown(&usage::balance(&answer));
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
