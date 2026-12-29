use anyhow::{Result, bail};
use clap::{Args, Subcommand};
use serde_json::{Map, Value, json};

use crate::{
    api::{self, Api},
    body::{self, Extra},
    output::{Output, PRIVATE, Page, count},
    text,
};

#[derive(Args)]
pub struct Monitor {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Watch a page, a search or a tool")]
    Add(Box<Add>),
    #[command(about = "Show your monitors")]
    List {
        #[arg(long, help = "The cursor from the last list")]
        cursor: Option<String>,
    },
    #[command(about = "Delete a monitor")]
    Remove {
        #[arg(help = "The id from `stophy monitor list`")]
        id: String,
    },
}

#[derive(Args)]
#[command(after_help = "Example for a price:
  stophy monitor add --run '{\"tool\":{\"provider\":\"amazon\",\"capability\":\"product\",\"options\":{\"product\":\"B0CX23V2ZK\"}}}' \\
    --field price.amount --below 100 --every 1d --webhook https://example.com/hook")]
struct Add {
    #[arg(
        value_name = "URL|WORDS",
        help = "A page like example.com, or words to search"
    )]
    target: Vec<String>,
    #[arg(long, value_name = "TIME", help = "15m, 1h, 6h, 1d or 7d")]
    every: String,
    #[arg(long, value_name = "URL", help = "Where to send each alert")]
    webhook: String,
    #[arg(
        long,
        value_name = "JSON",
        value_parser = body::object,
        help = "Watch any scrape or search body instead"
    )]
    run: Option<Map<String, Value>>,
    #[arg(long, value_name = "NAME", help = "Watch one field, like price.amount")]
    field: Option<String>,
    #[arg(
        long,
        value_name = "N",
        requires = "field",
        help = "Alert when the field goes below this"
    )]
    below: Option<f64>,
    #[arg(
        long,
        value_name = "N",
        requires = "field",
        help = "Alert when the field goes above this"
    )]
    above: Option<f64>,
    #[arg(long, help = "Alert only for new items in a list")]
    new: bool,
    #[arg(long, value_name = "TEXT", help = "A name to know it by")]
    name: Option<String>,
    #[command(flatten)]
    extra: Extra,
}

impl Monitor {
    pub async fn run(self, out: &Output) -> Result<()> {
        match self.command {
            Command::Add(add) => add.run(out).await,
            Command::List { cursor } => {
                let query: Vec<_> = cursor.iter().map(|at| ("cursor", at.as_str())).collect();
                let answer = Api::connect()?.get(&["monitor"], &query).await?;
                let data = answer.data();
                let items = text::list(&data["items"]);
                let found = items.len();
                let text = if found == 0 {
                    "No monitors yet.".to_owned()
                } else {
                    text::listing(data)
                };
                let mut page = Page::new("monitor", "list", &Value::Null, text);
                page.unsaved = items
                    .iter()
                    .any(|item| body::private(&item["run"]))
                    .then_some(PRIVATE);
                out.show(&answer, &page)?;
                out.footer(&answer, &[count(found, "monitor")]);
                if let Some(cursor) = data["next_cursor"].as_str() {
                    out.note(&format!("For more, add --cursor {cursor}"));
                }
                Ok(())
            }
            Command::Remove { id } => {
                let answer = Api::connect()?.delete(&["monitor", &id]).await?;
                let text = format!("Monitor {id} deleted.");
                out.show(&answer, &Page::new("monitor", &id, &Value::Null, text))
            }
        }
    }
}

impl Add {
    async fn run(self, out: &Output) -> Result<()> {
        let target = self.target.join(" ");
        let run = match (self.run, target.is_empty()) {
            (Some(run), true) => Value::Object(run),
            (None, false) => match api::page(&target) {
                Some(url) => json!({ "url": url }),
                None => json!({ "query": target }),
            },
            _ => bail!("Give a page or words to search, or --run, but not both."),
        };
        let mut alert = json!({});
        for (name, value) in [
            ("field", self.field.map(Value::from)),
            ("below", self.below.map(Value::from)),
            ("above", self.above.map(Value::from)),
            ("new", self.new.then_some(json!(true))),
        ] {
            if let Some(value) = value {
                alert[name] = value;
            }
        }
        let run = self.extra.with(run);
        let mut body = json!({
            "run": run,
            "every": self.every,
            "webhook": { "url": self.webhook },
        });
        if alert != json!({}) {
            body["alert"] = alert;
        }
        if let Some(name) = self.name {
            body["name"] = json!(name);
        }
        let answer = Api::connect()?.post(&["monitor"], &body).await?;
        let mut page = Page::new("monitor", "new", &body, text::listing(answer.data()));
        page.unsaved = body::private(&run).then_some(PRIVATE);
        out.show(&answer, &page)?;
        out.footer(&answer, &[]);
        Ok(())
    }
}
