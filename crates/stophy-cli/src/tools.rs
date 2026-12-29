use anyhow::Result;
use clap::Args;
use serde_json::json;

use crate::{
    api::Api,
    output::{Output, Page, count, dollars},
    text::{list, plain},
};

#[derive(Args)]
pub struct Tools {
    #[arg(
        required = true,
        value_name = "WORDS",
        help = "A site or topic, like reddit or hotels"
    )]
    words: Vec<String>,
}

impl Tools {
    pub async fn run(self, out: &Output) -> Result<()> {
        find(&self.words.join(" "), out).await
    }
}

pub async fn find(words: &str, out: &Output) -> Result<()> {
    let body = json!({ "query": words, "sources": ["tools"] });
    let answer = Api::connect()?.post(&["search"], &body).await?;
    let tools = list(&answer.data()["tools"]);
    let text: Vec<_> = tools
        .iter()
        .map(|tool| {
            let mut text = format!(
                "stophy tool {} {}\n{} {} a call.",
                plain(&tool["provider"]),
                plain(&tool["capability"]),
                plain(&tool["description"]),
                tool["price_usd"].as_f64().map(dollars).unwrap_or_default()
            );
            for (name, about) in tool["options"].as_object().into_iter().flatten() {
                let flag = name.replace('_', "-");
                text.push_str(&format!("\n  --{flag}  {}", plain(about)));
            }
            text
        })
        .collect();
    let text = if text.is_empty() {
        format!("No tool matches {words}. Try the name of a site, like amazon.")
    } else {
        text.join("\n\n")
    };
    out.show(&answer, &Page::new("tools", words, &body, text))?;
    out.footer(&answer, &[count(tools.len(), "tool")]);
    Ok(())
}
