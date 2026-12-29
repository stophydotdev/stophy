use anyhow::Result;
use clap::Args;
use serde_json::{Value, json};

use crate::{
    api::Api,
    body::Extra,
    output::{LIMIT, Output, Page, count},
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
        help = "Past hour to year: qdr:h, d, w, m or y"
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

struct Entry {
    head: String,
    text: String,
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
        let mut page = Page::new("search", &query, &body, whole(&entries));
        page.short = Some(shortened(&entries));
        out.show(&answer, &page)?;
        out.footer(&answer, &[count(entries.len(), "result")]);
        Ok(())
    }
}

fn entries(data: &Value) -> Vec<Entry> {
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
            Entry {
                head,
                text: text.join("\n\n"),
            }
        })
        .collect()
}

fn whole(entries: &[Entry]) -> String {
    laid_out(entries, str::to_owned)
}

fn shortened(entries: &[Entry]) -> String {
    let heads: usize = entries
        .iter()
        .map(|entry| entry.head.chars().count() + 10)
        .sum();
    let mut room = LIMIT.saturating_sub(heads);
    let mut left = entries.len();
    let mut sizes: Vec<_> = entries
        .iter()
        .map(|entry| entry.text.chars().count())
        .collect();
    sizes.sort_unstable();
    for size in sizes {
        if size * left > room {
            break;
        }
        room -= size;
        left -= 1;
    }
    let share = room.checked_div(left).unwrap_or(LIMIT);
    laid_out(entries, |text| text::cut(text, share))
}

fn laid_out(entries: &[Entry], shape: impl Fn(&str) -> String) -> String {
    if entries.is_empty() {
        return "No results.".to_owned();
    }
    entries
        .iter()
        .map(|entry| {
            format!("{}\n\n{}", entry.head, shape(&entry.text))
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}
