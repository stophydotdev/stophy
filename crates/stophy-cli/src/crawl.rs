use std::time::Duration;

use anyhow::{Result, bail};
use clap::Args;
use serde_json::{Value, json};
use tokio::time::sleep;

use crate::{
    api::{Answer, Api, address},
    body::{self, Extra},
    output::{Output, Page, count, dollars, note},
    text,
};

const PAUSE: Duration = Duration::from_secs(3);

#[derive(Args)]
pub struct Crawl {
    #[arg(
        value_name = "URL|ID",
        help = "Where to start, or the id of a crawl to read"
    )]
    target: String,
    #[arg(
        long,
        value_name = "N",
        help = "Most pages to read, up to 1000 (default 100)"
    )]
    limit: Option<u64>,
    #[arg(long, value_name = "N", help = "How many links deep to go (default 3)")]
    max_discovery_depth: Option<u64>,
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
    #[arg(
        long,
        value_name = "TEXT",
        help = "Say what you want and AI picks the options ($0.007)"
    )]
    prompt: Option<String>,
    #[arg(long, help = "Print the id and stop there")]
    no_wait: bool,
    #[arg(long, help = "Stop the crawl with this id")]
    cancel: bool,
    #[command(flatten)]
    extra: Extra,
}

impl Crawl {
    pub async fn run(self, out: &Output) -> Result<()> {
        let api = Api::connect()?;
        if self.target.starts_with("crawl_") {
            return known(&api, out, &self.target, self.cancel, !self.no_wait).await;
        }
        if self.cancel {
            bail!("Give the id of the crawl to stop, like crawl_123.");
        }
        let url = address(&self.target);
        let body = self.extra.with(json!({
            "url": url,
            "limit": self.limit,
            "max_discovery_depth": self.max_discovery_depth,
            "include_paths": self.include_paths,
            "exclude_paths": self.exclude_paths,
            "prompt": self.prompt,
        }));
        let started = api.post(&["crawl"], &body).await?;
        let data = started.data();
        let Some(id) = data["id"].as_str().filter(|_| !body::private(&body)) else {
            return show(out, &started, &url, &body);
        };
        if self.no_wait {
            let text = format!("Crawl {id} started. Read it with `stophy crawl {id}`.");
            out.show(&started, &Page::new("crawl", id, &body, text))?;
            out.footer(&started, &[]);
            return Ok(());
        }
        note(&format!(
            "Crawl {id} started. You can stop waiting and read it later with `stophy crawl {id}`."
        ));
        let answer = finished(&api, out, id, true).await?;
        show(out, &answer, &url, &body)
    }
}

async fn known(api: &Api, out: &Output, id: &str, cancel: bool, wait: bool) -> Result<()> {
    if cancel {
        let answer = api.delete(&["crawl", id]).await?;
        let cost = answer.data()["total_cost_usd"].as_f64().map(dollars);
        let text = format!("Crawl {id} stopped. It cost {}.", cost.unwrap_or_default());
        return out.show(&answer, &Page::new("crawl", id, &Value::Null, text));
    }
    let answer = finished(api, out, id, wait).await?;
    show(out, &answer, id, &Value::Null)
}

async fn finished(api: &Api, out: &Output, id: &str, wait: bool) -> Result<Answer> {
    let mut items = Vec::new();
    let mut cursor: Option<String> = None;
    let mut told = 0;
    loop {
        let query: Vec<_> = cursor.iter().map(|at| ("cursor", at.as_str())).collect();
        let mut answer = api.get(&["crawl", id], &query).await?;
        let data = &mut answer.body["data"];
        let page = match data["items"].take() {
            Value::Array(page) => page,
            _ => Vec::new(),
        };
        let empty = page.is_empty();
        items.extend(page);
        let next = data["next_cursor"].as_str().map(str::to_owned);
        let open = matches!(data["status"].as_str(), Some("queued" | "running"));
        if next.is_none() || (empty && !(open && wait)) {
            data["items"] = Value::Array(items);
            answer.text = answer.body.to_string();
            return Ok(answer);
        }
        let read = data["completed"].as_u64().unwrap_or_default();
        if open && read >= told + 10 {
            told = read;
            out.note(&format!("{read} of {} pages read", data["total"]));
        }
        cursor = next;
        if empty {
            sleep(PAUSE).await;
        }
    }
}

fn show(out: &Output, answer: &Answer, subject: &str, body: &Value) -> Result<()> {
    let data = answer.data();
    let items = text::list(&data["items"]);
    let (missed, read): (Vec<_>, Vec<_>) = items.iter().partition(|item| !item["error"].is_null());
    let pages: Vec<_> = read
        .iter()
        .map(|item| {
            let about = &item["metadata"];
            let title = about["title"].as_str().unwrap_or("Untitled");
            let url = about["url"].as_str().or(item["url"].as_str());
            format!(
                "Page: {title}\n{}\n\n{}",
                url.unwrap_or_default(),
                text::page(item).trim_end()
            )
        })
        .collect();
    let text = if pages.is_empty() {
        "No pages were read.".to_owned()
    } else {
        pages.join("\n\n---\n\n")
    };
    out.show(answer, &Page::new("crawl", subject, body, text))?;
    for item in missed.into_iter().chain(text::list(&data["failed"])) {
        out.note(&format!(
            "Not read: {} ({})",
            text::plain(&item["url"]),
            text::plain(&item["error"]["message"])
        ));
    }
    for url in text::list(&data["remaining"]) {
        out.note(&format!("Not reached: {}", text::plain(url)));
    }
    let status = text::plain(&data["status"]);
    let facts = [
        Some(status.clone()),
        Some(count(read.len(), "page")),
        data["total_cost_usd"].as_f64().map(dollars),
    ];
    out.footer(answer, &facts.into_iter().flatten().collect::<Vec<_>>());
    if status == "failed" {
        bail!(
            "The crawl failed: {}",
            text::plain(&data["error"]["message"])
        );
    }
    Ok(())
}
