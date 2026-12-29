use anyhow::{Result, bail};
use clap::{Args, Subcommand};
use serde_json::{Map, Value, json};

use crate::{
    api::{self, Api},
    body::{self, Extra},
    output::{Output, count},
    text,
};

#[derive(Args)]
pub struct Monitor {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(alias = "add", about = "Watch a page, a search or a tool")]
    Create(Box<Create>),
    #[command(about = "Show your monitors, or one with its last answer")]
    List {
        #[arg(help = "Show only this monitor")]
        id: Option<String>,
        #[arg(long, conflicts_with = "id", help = "The cursor from the last list")]
        cursor: Option<String>,
    },
    #[command(about = "Change, pause or resume a monitor")]
    Update(Update),
    #[command(alias = "remove", about = "Delete a monitor for good")]
    Delete {
        #[arg(help = "The id from `stophy monitor list`")]
        id: String,
    },
}

#[derive(Args)]
#[command(after_help = "Example for a price:
  stophy monitor create --run '{\"tool\":{\"provider\":\"amazon\",\"capability\":\"product\",\"options\":{\"product\":\"B0CX23V2ZK\"}}}' \\
    --field price.amount --below 100 --every 1d --webhook https://example.com/hook")]
struct Create {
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
    #[command(flatten)]
    alert: Alert,
    #[arg(long, value_name = "TEXT", help = "A name to know it by")]
    name: Option<String>,
    #[command(flatten)]
    extra: Extra,
}

#[derive(Args)]
struct Update {
    #[arg(help = "The id from `stophy monitor list`")]
    id: String,
    #[arg(long, conflicts_with = "resume", help = "Stop checking for now")]
    pause: bool,
    #[arg(long, help = "Start checking again")]
    resume: bool,
    #[arg(long, value_name = "TIME", help = "15m, 1h, 6h, 1d or 7d")]
    every: Option<String>,
    #[arg(long, value_name = "URL", help = "Where to send each alert")]
    webhook: Option<String>,
    #[command(flatten)]
    alert: Alert,
    #[arg(long, value_name = "TEXT", help = "A name to know it by")]
    name: Option<String>,
}

#[derive(Args)]
struct Alert {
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
}

impl Alert {
    fn body(self) -> Option<Value> {
        let alert = filled([
            ("field", self.field.map(Value::from)),
            ("below", self.below.map(Value::from)),
            ("above", self.above.map(Value::from)),
            ("new", self.new.then_some(json!(true))),
        ]);
        (!alert.is_empty()).then_some(Value::Object(alert))
    }
}

fn filled<const N: usize>(fields: [(&str, Option<Value>); N]) -> Map<String, Value> {
    fields
        .into_iter()
        .filter_map(|(name, value)| Some((name.to_owned(), value?)))
        .collect()
}

impl Monitor {
    pub async fn run(self, out: &Output) -> Result<()> {
        match self.command {
            Command::Create(create) => create.run(out).await,
            Command::Update(update) => update.run(out).await,
            Command::List { id: Some(id), .. } => {
                let answer = Api::connect()?.get(&["monitor", &id], &[]).await?;
                out.show(&answer, &text::listing(answer.data()))
            }
            Command::List { id: None, cursor } => {
                let query: Vec<_> = cursor.iter().map(|at| ("cursor", at.as_str())).collect();
                let answer = Api::connect()?.get(&["monitor"], &query).await?;
                let data = answer.data();
                let found = text::list(&data["items"]).len();
                let text = if found == 0 {
                    "No monitors yet.".to_owned()
                } else {
                    text::listing(data)
                };
                out.show(&answer, &text)?;
                out.footer(&answer, &[count(found, "monitor")]);
                if let Some(cursor) = data["next_cursor"].as_str() {
                    out.note(&format!("For more, add --cursor {cursor}"));
                }
                Ok(())
            }
            Command::Delete { id } => {
                let answer = Api::connect()?.delete(&["monitor", &id]).await?;
                let text = format!("Monitor {id} deleted.");
                out.show(&answer, &text)
            }
        }
    }
}

impl Create {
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
        let mut body = json!({
            "run": self.extra.with(run),
            "every": self.every,
            "webhook": { "url": self.webhook },
        });
        for (name, value) in [
            ("alert", self.alert.body()),
            ("name", self.name.map(Value::from)),
        ] {
            if let Some(value) = value {
                body[name] = value;
            }
        }
        let answer = Api::connect()?.post(&["monitor"], &body).await?;
        out.show(&answer, &text::listing(answer.data()))?;
        out.footer(&answer, &[]);
        Ok(())
    }
}

impl Update {
    async fn run(self, out: &Output) -> Result<()> {
        let body = filled([
            (
                "paused",
                (self.pause || self.resume).then_some(json!(self.pause)),
            ),
            ("every", self.every.map(Value::from)),
            ("webhook", self.webhook.map(|url| json!({ "url": url }))),
            ("alert", self.alert.body()),
            ("name", self.name.map(Value::from)),
        ]);
        if body.is_empty() {
            bail!("Say what to change, like --pause or --every 1h. Nothing was sent.");
        }
        let answer = Api::connect()?
            .patch(&["monitor", &self.id], &Value::Object(body))
            .await?;
        out.show(&answer, &text::listing(answer.data()))
    }
}
