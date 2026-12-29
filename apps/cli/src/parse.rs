use std::{fs, path::Path};

use anyhow::{Context, Result};
use clap::Args;
use reqwest::multipart::{Form, Part};
use serde_json::{Value, json};

use crate::{
    api::Api,
    body::{self, Extra},
    output::{Output, count},
    part, text,
};

#[derive(Args)]
pub struct Parse {
    #[arg(value_name = "FILE|URL", help = "A file, or an address with https://")]
    target: String,
    #[arg(long, value_name = "RANGE", help = "Only these pages, like 3 or 1-5")]
    pages: Option<String>,
    #[arg(
        long,
        value_name = "LIST",
        value_delimiter = ',',
        help = "markdown, html, links, images, pages, summary (default markdown)"
    )]
    formats: Vec<String>,
    #[arg(
        long,
        value_name = "JSON",
        value_parser = body::schema,
        help = "Pull out these fields: a JSON schema or its file ($0.007 more)"
    )]
    schema: Option<Value>,
    #[arg(
        long,
        value_name = "MODE",
        help = "Read scanned pages: auto, off or force"
    )]
    ocr: Option<String>,
    #[command(flatten)]
    part: part::Part,
    #[command(flatten)]
    extra: Extra,
}

impl Parse {
    pub async fn run(self, out: &Output) -> Result<()> {
        self.part.check(out)?;
        let linked = ["http://", "https://"]
            .iter()
            .any(|start| self.target.starts_with(start));
        let mut formats: Vec<_> = self.formats.into_iter().map(Value::String).collect();
        formats.extend(
            self.schema
                .map(|schema| json!({ "type": "json", "schema": schema })),
        );
        let body = self.extra.with(json!({
            "url": linked.then_some(&self.target),
            "pages": self.pages,
            "formats": formats,
            "ocr": self.ocr,
        }));
        let api = Api::connect()?;
        let answer = if linked {
            api.post(&["parse"], &body).await?
        } else {
            let bytes = fs::read(&self.target).with_context(|| {
                format!(
                    "Could not read {}. An address needs https:// in front",
                    self.target
                )
            })?;
            let name = Path::new(&self.target)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let form = Form::new()
                .text("options", body.to_string())
                .part("file", Part::bytes(bytes).file_name(name));
            api.upload(&["parse"], form).await?
        };
        let data = answer.data();
        let (text, more) = self.part.of(text::page(data));
        out.show(&answer, &text)?;
        out.footer(&answer, &facts(&data["metadata"]));
        if let Some(more) = more {
            out.note(&more);
        }
        Ok(())
    }
}

fn facts(about: &Value) -> Vec<String> {
    let number = |name: &str| {
        about[name]
            .as_u64()
            .and_then(|number| usize::try_from(number).ok())
            .unwrap_or_default()
    };
    let (read, total) = (number("num_pages"), number("total_pages"));
    let pages = if read < total {
        format!("{read} of {}", count(total, "page"))
    } else {
        count(read, "page")
    };
    [
        about["title"].as_str().map(str::to_owned),
        Some(pages),
        (about["truncated"] == true).then(|| "the document was cut".to_owned()),
    ]
    .into_iter()
    .flatten()
    .collect()
}
