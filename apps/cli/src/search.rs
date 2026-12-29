use anyhow::Result;
use clap::Args;
use serde_json::{Value, json};

use crate::{
    api::Api,
    body::Extra,
    output::{Output, count},
    text,
};

#[derive(Args)]
pub struct Search {
    #[arg(required = true, value_name = "WORDS", help = "What to search for")]
    words: Vec<String>,
    #[arg(
        long,
        value_name = "N",
        help = "Results per source, 1 to 100 (default 10)"
    )]
    limit: Option<u64>,
    #[arg(
        long,
        value_name = "LIST",
        value_delimiter = ',',
        help = "web, news, images (default web)"
    )]
    sources: Vec<String>,
    #[arg(
        long,
        value_name = "RANGE",
        help = "Only recent results: qdr:d, qdr:w, qdr:m or qdr:y (qdr:h with --sources news)"
    )]
    tbs: Option<String>,
    #[arg(
        long,
        value_name = "LIST",
        value_delimiter = ',',
        help = "Only these sites"
    )]
    include_domains: Vec<String>,
    #[arg(
        long,
        value_name = "LIST",
        value_delimiter = ',',
        help = "Never these sites"
    )]
    exclude_domains: Vec<String>,
    #[arg(long, value_name = "CODE", help = "Country, like us or de")]
    country: Option<String>,
    #[arg(long, help = "Add each page's full text ($0.001 more per page)")]
    read: bool,
    #[command(flatten)]
    extra: Extra,
}

impl Search {
    pub async fn run(self, out: &Output) -> Result<()> {
        let query = self.words.join(" ");
        let body = self.extra.with(json!({
            "query": query,
            "limit": self.limit,
            "sources": self.sources,
            "tbs": self.tbs,
            "include_domains": self.include_domains,
            "exclude_domains": self.exclude_domains,
            "country": self.country,
            "scrape_options": self.read.then(|| json!({ "formats": ["markdown"] })),
        }));
        let answer = Api::connect()?.post(&["search"], &body).await?;
        let entries = entries(answer.data());
        let text = if entries.is_empty() {
            "No results.".to_owned()
        } else {
            entries.join("\n\n")
        };
        out.show(&answer, &text)?;
        out.footer(&answer, &[count(entries.len(), "result")]);
        Ok(())
    }
}

fn entries(data: &Value) -> Vec<String> {
    ["web", "news", "images"]
        .into_iter()
        .flat_map(|source| {
            text::list(&data[source])
                .iter()
                .map(move |hit| (source, hit))
        })
        .map(|(source, hit)| {
            let title = hit["title"].as_str().unwrap_or("Untitled");
            let kind = if source == "web" {
                String::new()
            } else {
                format!(" ({source})")
            };
            let mut head = format!("## {}. {title}{kind}", hit["position"]);
            let about: Vec<_> = ["publisher", "date"]
                .iter()
                .filter_map(|name| hit[name].as_str())
                .collect();
            for line in [
                &text::plain(&hit["url"]),
                &text::plain(&hit["image"]),
                &about.join(", "),
            ] {
                if !line.is_empty() {
                    head.push('\n');
                    head.push_str(line);
                }
            }
            let text: Vec<_> = [text::plain(&hit["description"]), text::page(&hit["page"])]
                .into_iter()
                .filter(|text| !text.trim().is_empty())
                .collect();
            format!("{head}\n\n{}", text.join("\n\n"))
                .trim_end()
                .to_owned()
        })
        .collect()
}
