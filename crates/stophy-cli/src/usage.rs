use anyhow::Result;
use clap::Args;

use crate::{
    api::{Answer, Api},
    output::{Output, Page, dollars},
    text::{list, listing, plain},
};

#[derive(Args)]
pub struct Usage {
    #[arg(value_name = "REQUEST_ID", help = "Show what one call cost")]
    id: Option<String>,
}

impl Usage {
    pub async fn run(self, out: &Output) -> Result<()> {
        let api = Api::connect()?;
        let (answer, text) = if let Some(id) = &self.id {
            let answer = api.get(&["usage", id], &[]).await?;
            let text = listing(answer.data());
            (answer, text)
        } else {
            let answer = read(&api).await?;
            let text = table(&answer);
            (answer, text)
        };
        let page = Page {
            text,
            ..Page::default()
        };
        out.show(&answer, &page)
    }
}

pub async fn read(api: &Api) -> Result<Answer> {
    api.get(&["usage"], &[("by", "endpoint")]).await
}

pub fn balance(answer: &Answer) -> String {
    let amount = answer.data()["balance_usd"].as_f64().map(dollars);
    format!(
        "Balance: {}",
        amount
            .as_deref()
            .unwrap_or("unknown. This key can't read it.")
    )
}

fn table(answer: &Answer) -> String {
    let data = answer.data();
    let mut lines = vec![
        balance(answer),
        format!("\n{} to {}", plain(&data["from"]), plain(&data["to"])),
    ];
    for spent in list(&data["usage"]) {
        let cost = spent["cost_usd"].as_f64().map(dollars);
        lines.push(format!(
            "{:<20} {:>6} calls  {}",
            plain(&spent["endpoint"]),
            plain(&spent["requests"]),
            cost.unwrap_or_default()
        ));
    }
    if list(&data["usage"]).is_empty() {
        lines.push("Nothing spent.".to_owned());
    }
    lines.join("\n")
}
