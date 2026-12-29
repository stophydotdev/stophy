use anyhow::{Result, bail};
use clap::Args;
use serde_json::{Value, json};

use crate::{
    api::{Api, address},
    body::{self, Extra},
    output::{self, Output},
    part::Part,
    text,
};

#[derive(Args)]
pub struct Scrape {
    #[arg(help = "The page to read")]
    url: String,
    #[arg(
        long,
        value_name = "LIST",
        value_delimiter = ',',
        help = "markdown, html, links, images, summary, screenshot (default markdown)"
    )]
    formats: Vec<String>,
    #[arg(
        long,
        value_name = "TEXT",
        help = "Answer a question about the page ($0.007 more)"
    )]
    question: Option<String>,
    #[arg(
        long,
        value_name = "JSON",
        value_parser = body::schema,
        help = "Pull out these fields: a JSON schema or its file ($0.007 more)"
    )]
    schema: Option<Value>,
    #[arg(long, value_name = "BOOL", help = "false keeps menus, footers and ads")]
    only_main_content: Option<bool>,
    #[arg(
        long,
        value_name = "WAIT",
        help = "Wait for milliseconds or a CSS selector"
    )]
    wait_for: Option<String>,
    #[arg(
        long,
        value_name = "CODE",
        help = "Read from this country, like us or de"
    )]
    country: Option<String>,
    #[arg(long, value_name = "KIND", help = "auto, standard or premium ($0.004)")]
    proxy: Option<String>,
    #[arg(
        long,
        value_name = "MS",
        help = "Oldest saved copy to accept (default 4 hours, 0 reads the page now)"
    )]
    max_age: Option<u64>,
    #[command(flatten)]
    part: Part,
    #[arg(long, hide = true)]
    parser: Option<String>,
    #[command(flatten)]
    extra: Extra,
}

impl Scrape {
    pub async fn run(self, out: &Output) -> Result<()> {
        if let Some(parser) = self.parser {
            let site = parser.split('-').next().unwrap_or_default();
            bail!("Parsers are now site tools. Run `stophy tool {site}` to find yours.");
        }
        self.part.check(out)?;
        let url = address(&self.url);
        let mut formats: Vec<_> = self.formats.into_iter().map(Value::String).collect();
        formats.extend(
            self.question
                .map(|question| json!({ "type": "question", "question": question })),
        );
        formats.extend(
            self.schema
                .map(|schema| json!({ "type": "json", "schema": schema })),
        );
        let wait_for = self.wait_for.map(|wait| match wait.parse::<u64>() {
            Ok(milliseconds) => json!(milliseconds),
            Err(_) => json!(wait),
        });
        let body = self.extra.with(json!({
            "url": url,
            "formats": formats,
            "only_main_content": self.only_main_content,
            "wait_for": wait_for,
            "location": self.country.map(|country| json!({ "country": country })),
            "proxy": self.proxy,
            "max_age": self.max_age,
        }));
        if pictured(&body) {
            out.place_for_pictures(body::private(&body))?;
        }
        let answer = Api::connect()?.post(&["scrape"], &body).await?;
        let data = answer.data();
        let (text, more) = self.part.of(text::page(data));
        let pictures: Vec<_> = std::iter::once(&data["screenshot"])
            .chain(text::list(&data["actions"]["screenshots"]))
            .filter_map(|picture| picture.as_str().map(str::to_owned))
            .collect();
        out.show_with_pictures(&answer, &text, &pictures, &output::name(&url, &body))?;
        out.footer(&answer, &facts(data));
        if let Some(more) = more {
            out.note(&more);
        }
        Ok(())
    }
}

fn pictured(body: &Value) -> bool {
    let shot = |step: &Value| step == "screenshot" || step["type"] == "screenshot";
    ["formats", "actions"]
        .iter()
        .any(|name| text::list(&body[name]).iter().any(shot))
}

fn facts(data: &Value) -> Vec<String> {
    let about = &data["metadata"];
    let status = about["status_code"].as_u64().filter(|code| *code >= 400);
    [
        about["title"].as_str().map(str::to_owned),
        about["url"].as_str().map(str::to_owned),
        status.map(|code| format!("the site answered {code}")),
        about["cached_at"]
            .as_str()
            .map(|at| format!("saved copy from {at}")),
    ]
    .into_iter()
    .flatten()
    .collect()
}
