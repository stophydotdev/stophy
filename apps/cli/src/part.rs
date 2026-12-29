use std::num::NonZeroUsize;

use anyhow::bail;
use clap::Args;

use crate::{
    output::{Output, count, thousands},
    text,
};

#[derive(Args)]
pub struct Part {
    #[arg(
        long,
        value_name = "N",
        value_parser = most,
        help = "Print at most N characters. The next part is a new paid read"
    )]
    max_chars: Option<NonZeroUsize>,
    #[arg(
        long,
        value_name = "N",
        help = "Start at this character, to get the next part"
    )]
    start: Option<usize>,
}

fn most(text: &str) -> Result<NonZeroUsize, &'static str> {
    text.parse().map_err(|_| "use a whole number, 1 or more")
}

impl Part {
    pub fn check(&self, out: &Output) -> anyhow::Result<()> {
        if out.json && (self.max_chars.is_some() || self.start.is_some()) {
            bail!(
                "--json is always the whole answer. Leave out --max-chars and --start. Nothing was sent."
            );
        }
        Ok(())
    }

    pub fn of(&self, whole: String) -> (String, Option<String>) {
        let start = self.start.unwrap_or_default();
        let most = self.max_chars.map_or(usize::MAX, NonZeroUsize::get);
        let total = whole.chars().count();
        if start > 0 && start >= total {
            let said = format!(
                "There is no text at --start {start}. This has {}.",
                count(total, "character")
            );
            return (String::new(), Some(said));
        }
        let part = text::part(&whole, start, most);
        let end = start + part.chars().count();
        let more = (end < total).then(|| {
            format!(
                "This is part of {} characters. For the next part, add --start {end}. That is a new paid read.",
                thousands(total)
            )
        });
        (part.to_owned(), more)
    }
}
