use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};
use serde_json::{Value, json};
use tokio::signal::ctrl_c;

use crate::{
    api::{Api, address},
    body::Extra,
    output::{Output, Page, dollars, note},
    text::{list, plain},
};

const VERBS: [&str; 10] = [
    "goto",
    "back",
    "click",
    "write",
    "select",
    "press",
    "scroll",
    "wait",
    "screenshot",
    "tab",
];

const UNSAVED: &str = "Browser pages are not saved. Here is everything. Add -o FILE to keep it.";

const STEPS: &str =
    "Steps, each in quotes. Numbers come from the page text, like [3] button \"Sign in\":
  \"goto example.com\"   \"back\"               \"tab 2\"
  \"click 3\"            \"write 2 my words\"   \"select 4 Large\"
  \"press Enter\"        \"scroll down\"        \"wait 500\"
  \"screenshot\"         (needs -o page.png)
A step can also be the API's JSON. With no steps you get the page as it is.";

#[derive(Args)]
pub struct Browser {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Open a browser ($0.06 an hour plus $0.20 per GB)")]
    Open {
        #[arg(help = "The first page to go to")]
        url: Option<String>,
        #[arg(
            long,
            value_name = "MS",
            help = "Close by itself after this (default 900000)"
        )]
        timeout: Option<u64>,
        #[arg(
            long,
            value_name = "KIND",
            help = "residential ($5 per GB instead) or none"
        )]
        proxy: Option<String>,
        #[arg(long, value_name = "CODE", help = "Country, with --proxy residential")]
        country: Option<String>,
        #[arg(long, value_name = "ID", help = "Start with a profile's cookies")]
        profile_id: Option<String>,
        #[command(flatten)]
        extra: Extra,
    },
    #[command(about = "Take steps, then print the page", after_help = STEPS)]
    Act {
        #[arg(help = "The id from `stophy browser open`")]
        id: String,
        #[arg(help = "What to do, in order")]
        steps: Vec<String>,
    },
    #[command(about = "Close a browser")]
    Close {
        #[arg(help = "The id from `stophy browser open`")]
        id: String,
    },
}

impl Browser {
    pub async fn run(self, out: &Output) -> Result<()> {
        match self.command {
            Command::Open {
                url,
                timeout,
                proxy,
                country,
                profile_id,
                extra,
            } => {
                let body = extra.with(json!({
                    "timeout": timeout,
                    "proxy": proxy,
                    "country": country,
                    "profile_id": profile_id,
                }));
                open(out, url, &body).await
            }
            Command::Act { id, steps } => act(out, &id, &steps).await,
            Command::Close { id } => close(out, &id).await,
        }
    }
}

async fn open(out: &Output, url: Option<String>, body: &Value) -> Result<()> {
    let api = Api::connect()?;
    let mut interrupt = tokio::spawn(ctrl_c());
    let mut answer = api.post(&["browsers"], body).await?;
    let id = plain(&answer.data()["id"]);
    let traffic = if body["proxy"] == "residential" {
        "$5"
    } else {
        "$0.20"
    };
    note(&format!(
        "Browser {id} is open. It costs $0.06 an hour plus {traffic} per GB. Close it with `stophy browser close {id}`."
    ));
    let first = async {
        let Some(url) = url else { return Ok(None) };
        let first = json!({ "actions": [{ "type": "goto", "url": address(&url) }] });
        api.post(&["browsers", &id, "act"], &first).await.map(Some)
    };
    let first = tokio::select! {
        biased;
        Ok(Ok(())) = &mut interrupt => bail!("Stopped. {}", ended(&api, &id).await),
        first = first => first,
    };
    let first = match first {
        Ok(first) => first,
        Err(error) => {
            note(&ended(&api, &id).await);
            return Err(error);
        }
    };
    if let Some(page) = &first
        && let Err(error) = worked(page.data())
    {
        note(&ended(&api, &id).await);
        if out.json {
            out.show(page, &Page::default())?;
        }
        return Err(error);
    }
    let mut text = [
        ("Browser", "id"),
        ("Watch it", "live_url"),
        ("Let a person use it", "takeover_url"),
        ("Closes by itself at", "expires_at"),
    ]
    .map(|(label, name)| format!("{label}: {}", plain(&answer.data()[name])))
    .join("\n");
    if let Some(page) = first {
        text.push_str(&format!("\n\n{}", seen(page.data())));
        answer.body["data"]["page"] = page.data().clone();
        answer.text = answer.body.to_string();
    }
    let page = Page {
        text,
        unsaved: Some(UNSAVED),
        ..Page::default()
    };
    out.show(&answer, &page)
}

async fn ended(api: &Api, id: &str) -> String {
    match api.delete(&["browsers", id]).await {
        Ok(answer) => closed(id, answer.data()),
        Err(error) => {
            format!("Browser {id} may still be open ({error:#}). Run `stophy browser close {id}`.")
        }
    }
}

fn closed(id: &str, data: &Value) -> String {
    let seconds = data["duration_ms"].as_u64().unwrap_or_default() / 1_000;
    let cost = data["total_cost_usd"].as_f64().map(dollars);
    format!(
        "Browser {id} is {}. It ran for {seconds} seconds and cost {}.",
        plain(&data["status"]),
        cost.as_deref().unwrap_or("an unknown amount")
    )
}

fn worked(data: &Value) -> Result<()> {
    if let Some(at) = data["failed"]["action"].as_u64() {
        bail!(
            "Step {} did not work: {} Later steps did not run.",
            at + 1,
            plain(&data["failed"]["message"])
        );
    }
    Ok(())
}

async fn act(out: &Output, id: &str, steps: &[String]) -> Result<()> {
    let steps = one_or_more(steps);
    let mut actions = Vec::new();
    for text in &steps {
        actions.extend(step(text)?);
    }
    if actions.iter().any(|step| step["type"] == "screenshot") {
        out.place_for_pictures(true)?;
    }
    let body = json!({ "actions": actions });
    let answer = Api::connect()?
        .post(&["browsers", id, "act"], &body)
        .await?;
    let data = answer.data();
    let page = Page {
        text: seen(data),
        pictures: list(&data["screenshots"]).iter().map(plain).collect(),
        unsaved: Some(UNSAVED),
        ..Page::default()
    };
    out.show(&answer, &page)?;
    worked(data)
}

async fn close(out: &Output, id: &str) -> Result<()> {
    let answer = Api::connect()?.delete(&["browsers", id]).await?;
    let text = closed(id, answer.data());
    out.show(
        &answer,
        &Page {
            text,
            ..Page::default()
        },
    )
}

fn seen(page: &Value) -> String {
    let mut lines = vec![plain(&page["title"]), plain(&page["url"])];
    lines.retain(|line| !line.is_empty());
    let tabs = list(&page["tabs"]);
    if tabs.len() > 1 {
        for (at, tab) in tabs.iter().enumerate() {
            let open = if tab["open"] == true { " (open)" } else { "" };
            lines.push(format!("Tab {}: {}{open}", at + 1, plain(&tab["url"])));
        }
    }
    for said in list(&page["dialogs"]) {
        lines.push(format!("The page asked \"{}\". We said OK.", plain(said)));
    }
    if page["more_above"] == true {
        lines.push("\n(more above: scroll up)".to_owned());
    }
    lines.push(format!("\n{}", plain(&page["content"])));
    if page["more_below"] == true {
        lines.push("\n(more below: scroll down)".to_owned());
    }
    lines.join("\n")
}

fn verb(text: &str) -> bool {
    let first = text.split_whitespace().next().unwrap_or_default();
    VERBS.contains(&first) || text.starts_with(['{', '['])
}

fn one_or_more(steps: &[String]) -> Vec<String> {
    match steps {
        [first, second, ..] if VERBS.contains(&first.as_str()) && !verb(second) => {
            vec![steps.join(" ")]
        }
        _ => steps.to_vec(),
    }
}

fn step(text: &str) -> Result<Vec<Value>> {
    if text.starts_with(['{', '[']) {
        let step = serde_json::from_str(text).with_context(|| format!("`{text}` is not JSON"))?;
        return Ok(match step {
            Value::Array(steps) => steps,
            step => vec![step],
        });
    }
    let (verb, rest) = text.trim().split_once(' ').unwrap_or((text.trim(), ""));
    let rest = rest.trim();
    let wrong = || format!("`{text}` is not a step. Run `stophy browser act --help`.");
    let step = match (verb, rest) {
        ("back" | "screenshot", "") => json!({ "type": verb }),
        ("scroll", _) => {
            let mut step = json!({ "type": verb });
            for word in rest.split_whitespace() {
                match word.parse::<u32>() {
                    Ok(amount) => step["amount"] = json!(amount),
                    Err(_) => step["direction"] = json!(word),
                }
            }
            step
        }
        (_, "") => bail!(wrong()),
        ("goto", url) => json!({ "type": verb, "url": address(url) }),
        ("press", key) => json!({ "type": verb, "key": key }),
        ("tab", number) => {
            json!({ "type": verb, "number": number.parse::<u32>().with_context(wrong)? })
        }
        ("wait", rest) => match rest.parse::<u64>() {
            Ok(milliseconds) => json!({ "type": verb, "milliseconds": milliseconds }),
            Err(_) => json!({ "type": verb, "selector": rest }),
        },
        ("click", rest) => match rest.parse::<u32>() {
            Ok(mark) => json!({ "type": verb, "ref": mark }),
            Err(_) => json!({ "type": verb, "selector": rest }),
        },
        ("write" | "select", rest) => {
            let (mark, words) = rest.split_once(' ').with_context(wrong)?;
            let mark: u32 = mark.parse().with_context(wrong)?;
            let name = if verb == "write" { "text" } else { "option" };
            let mut step = json!({ "type": verb, "ref": mark });
            step[name] = json!(words);
            step
        }
        _ => bail!(wrong()),
    };
    Ok(vec![step])
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{one_or_more, step};

    #[test]
    fn short_steps_become_the_api_actions() -> anyhow::Result<()> {
        for (text, action) in [
            (
                "goto example.com",
                json!({"type": "goto", "url": "https://example.com"}),
            ),
            ("back", json!({"type": "back"})),
            ("click 3", json!({"type": "click", "ref": 3})),
            ("click #buy", json!({"type": "click", "selector": "#buy"})),
            (
                "write 2 two words",
                json!({"type": "write", "ref": 2, "text": "two words"}),
            ),
            (
                "select 4 Large",
                json!({"type": "select", "ref": 4, "option": "Large"}),
            ),
            (
                "scroll up 300",
                json!({"type": "scroll", "amount": 300, "direction": "up"}),
            ),
            ("wait 500", json!({"type": "wait", "milliseconds": 500})),
            (r#"{"type":"back"}"#, json!({"type": "back"})),
        ] {
            assert_eq!(step(text)?, [action], "{text}");
        }
        for text in ["click", "write hello", "fly away", "{", "back 3"] {
            assert!(step(text).is_err(), "{text}");
        }
        Ok(())
    }

    #[test]
    fn a_step_without_quotes_still_works() {
        let steps = |given: &[&str]| {
            one_or_more(
                &given
                    .iter()
                    .map(|&text| text.to_owned())
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            steps(&["write", "2", "two", "words"]),
            ["write 2 two words"]
        );
        assert_eq!(steps(&["back", "click 3"]), ["back", "click 3"]);
    }
}
