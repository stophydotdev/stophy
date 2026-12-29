use anyhow::Result;
use clap::Args;
use serde_json::json;

use crate::{
    api::{Api, address},
    body::Extra,
    output::{Output, Page, count},
    text,
};

#[derive(Args)]
pub struct Map {
    #[arg(help = "The site to list")]
    url: String,
    #[arg(long, value_name = "WORDS", help = "Only pages about this")]
    search: Option<String>,
    #[arg(long, value_name = "N", help = "Most pages to list (default 5000)")]
    limit: Option<u64>,
    #[arg(
        long,
        value_name = "LIST",
        value_delimiter = ',',
        help = "Only paths that match, like /docs/"
    )]
    include_paths: Vec<String>,
    #[arg(
        long,
        value_name = "LIST",
        value_delimiter = ',',
        help = "Skip paths that match"
    )]
    exclude_paths: Vec<String>,
    #[arg(long, help = "List subdomains too")]
    include_subdomains: bool,
    #[command(flatten)]
    extra: Extra,
}

impl Map {
    pub async fn run(self, out: &Output) -> Result<()> {
        let url = address(&self.url);
        let body = self.extra.with(json!({
            "url": url,
            "search": self.search,
            "limit": self.limit,
            "include_paths": self.include_paths,
            "exclude_paths": self.exclude_paths,
            "include_subdomains": self.include_subdomains.then_some(true),
        }));
        let answer = Api::connect()?.post(&["map"], &body).await?;
        let links = &answer.data()["links"];
        let found = text::list(links).len();
        let text = if found == 0 {
            "No pages found.".to_owned()
        } else {
            text::links(links)
        };
        out.show(&answer, &Page::new("map", &url, &body, text))?;
        out.footer(&answer, &[count(found, "page")]);
        Ok(())
    }
}
