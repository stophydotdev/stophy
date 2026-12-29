use anyhow::{Context, Result, bail};
use clap::Args;
use serde_json::{Map, Value, json};

use crate::{
    api::{Api, Refused},
    output::{Output, Page, count},
    text, tools,
};

#[derive(Args)]
#[command(after_help = "Example: stophy tool reddit search --query rust --sort top")]
pub struct Tool {
    #[arg(help = "The site, like reddit")]
    site: String,
    #[arg(help = "What to get from it, like search")]
    name: String,
    #[arg(
        value_name = "--OPTION VALUE",
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "The tool's own options. See them with `stophy tools <site>`"
    )]
    given: Vec<String>,
}

#[derive(Default)]
struct Asked {
    options: Map<String, Value>,
    top: Map<String, Value>,
    help: bool,
}

impl Tool {
    pub async fn run(self, mut out: Output) -> Result<()> {
        let mut asked = read(&self.given, &mut out)?;
        if asked.help {
            return tools::find(&format!("{} {}", self.site, self.name), &out).await;
        }
        let api = Api::connect()?;
        let (body, answer) = loop {
            let mut body = json!({ "tool": {
                "provider": self.site,
                "capability": self.name,
                "options": asked.options,
            }});
            for (name, value) in &asked.top {
                body[name] = value.clone();
            }
            match api.post(&["scrape"], &body).await {
                Ok(answer) => break (body, answer),
                Err(error) => {
                    let (name, value) = retyped(&error, &asked.options).ok_or(error)?;
                    asked.options.insert(name, value);
                }
            }
        };
        let data = answer.data();
        let subject = format!("{} {}", self.site, self.name);
        out.show(
            &answer,
            &Page::new("tool", &subject, &body, text::listing(data)),
        )?;
        let found = data["items"].as_array().map(|items| items.len());
        let facts: Vec<_> = found
            .map(|found| count(found, "result"))
            .into_iter()
            .collect();
        out.footer(&answer, &facts);
        if let Some(cursor) = data["next_cursor"].as_str() {
            out.note(&format!("For more, add --cursor {cursor}"));
        }
        Ok(())
    }
}

fn read(given: &[String], out: &mut Output) -> Result<Asked> {
    let mut asked = Asked::default();
    let mut given = given.iter().peekable();
    while let Some(flag) = given.next() {
        let (flag, joined) = flag
            .split_once('=')
            .map_or((flag.as_str(), None), |(flag, value)| (flag, Some(value)));
        match flag {
            "--json" => out.json = true,
            "-h" | "--help" => asked.help = true,
            "--zero-data-retention" => {
                asked
                    .top
                    .insert("zero_data_retention".to_owned(), json!(true));
            }
            "-o" | "--output" => {
                let file = joined.or_else(|| given.next().map(String::as_str));
                out.file = Some(file.context("Add a file name after -o.")?.to_owned());
            }
            _ => {
                let Some(name) = flag.strip_prefix("--").filter(|name| !name.is_empty()) else {
                    bail!("Write each option as --name value. `{flag}` has no name.");
                };
                let value = joined
                    .or_else(|| {
                        given
                            .next_if(|next| !next.starts_with("--"))
                            .map(String::as_str)
                    })
                    .unwrap_or("true");
                let name = name.replace('-', "_");
                let place = if name == "max_age" {
                    &mut asked.top
                } else {
                    &mut asked.options
                };
                place.insert(name, typed(value));
            }
        }
    }
    Ok(asked)
}

fn typed(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(Value::Bool(value)) => json!(value),
        Ok(Value::Number(number)) if number.to_string().as_str() == text => number.into(),
        Ok(value @ (Value::Array(_) | Value::Object(_))) => value,
        _ => json!(text),
    }
}

fn retyped(error: &anyhow::Error, options: &Map<String, Value>) -> Option<(String, Value)> {
    let refused = error.downcast_ref::<Refused>()?;
    let name = refused.body["error"]["param"]
        .as_str()?
        .strip_prefix("tool.options.")?;
    let value = options.get(name)?;
    let text = text::plain(value);
    if refused.message.contains("a string") && !value.is_string() {
        return Some((name.to_owned(), json!(text)));
    }
    if refused.message.contains("a sequence") && !value.is_array() {
        let items: Vec<_> = text.split(',').map(str::trim).collect();
        return Some((name.to_owned(), json!(items)));
    }
    None
}
