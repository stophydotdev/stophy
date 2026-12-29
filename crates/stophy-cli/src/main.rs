mod api;
mod body;
mod browser;
mod config;
mod crawl;
mod init;
mod login;
mod logout;
mod map;
mod mcp;
mod monitor;
mod output;
mod parse;
mod removed;
mod scrape;
mod search;
mod status;
mod text;
mod tool;
mod tools;
mod update;
mod usage;

use std::{env, process::ExitCode};

use anyhow::Result;
use clap::{Parser, Subcommand};

use crate::{api::Refused, output::Output};

const EXAMPLES: &str = "Examples:
  stophy search rust web frameworks --limit 5
  stophy scrape https://example.com
  stophy tools reddit
  stophy tool reddit search --query rust

Results over 8,000 characters are saved in .stophy/ and the first part is shown.";

#[derive(Parser)]
#[command(
    name = "stophy",
    bin_name = "stophy",
    version,
    about = "Search, read and act on the web.",
    after_help = EXAMPLES,
    disable_help_subcommand = true
)]
struct Cli {
    #[command(flatten)]
    out: Output,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Search the web")]
    Search(search::Search),
    #[command(about = "Read one page")]
    Scrape(scrape::Scrape),
    #[command(about = "List a site's pages")]
    Map(map::Map),
    #[command(about = "Read many pages of a site")]
    Crawl(crawl::Crawl),
    #[command(about = "Read a PDF, Word file or other document")]
    Parse(parse::Parse),
    #[command(about = "Find site tools and their options (free)")]
    Tools(tools::Tools),
    #[command(about = "Get data from one site with a tool")]
    Tool(tool::Tool),
    #[command(about = "Use a real browser")]
    Browser(browser::Browser),
    #[command(about = "Get a webhook when a page or search changes")]
    Monitor(monitor::Monitor),
    #[command(about = "Sign in")]
    Login(login::Login),
    #[command(about = "Remove the saved key")]
    Logout,
    #[command(about = "Show what you spent in the last 30 days")]
    Usage(usage::Usage),
    #[command(about = "Check your key and balance")]
    Status,
    #[command(about = "Set up Stophy in your coding agent")]
    Init(init::Init),
    #[command(hide = true, about = "Show how to connect the hosted MCP server")]
    Mcp,
    #[command(hide = true, name = update::COMMAND)]
    UpdateCheck,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mut args: Vec<_> = env::args_os().collect();
    if args.len() < 2 {
        args.push("--help".into());
    }
    if let Some(advice) = removed::advice(&args) {
        output::note(&advice);
        return ExitCode::from(2);
    }
    let cli = Cli::try_parse_from(args).unwrap_or_else(|error| error.exit());
    let quiet = matches!(cli.command, Command::UpdateCheck);
    let json = cli.out.json;
    let done = run(cli).await;
    if !quiet {
        update::notice();
    }
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            failed(&error, json);
            ExitCode::FAILURE
        }
    }
}

async fn run(Cli { out, command }: Cli) -> Result<()> {
    match command {
        Command::Search(command) => command.run(&out).await,
        Command::Scrape(command) => command.run(&out).await,
        Command::Map(command) => command.run(&out).await,
        Command::Crawl(command) => command.run(&out).await,
        Command::Parse(command) => command.run(&out).await,
        Command::Tools(command) => command.run(&out).await,
        Command::Tool(command) => command.run(out).await,
        Command::Browser(command) => command.run(&out).await,
        Command::Monitor(command) => command.run(&out).await,
        Command::Login(command) => command.run().await,
        Command::Logout => logout::run().await,
        Command::Usage(command) => command.run(&out).await,
        Command::Status => status::run(&out).await,
        Command::Init(command) => command.run().await,
        Command::Mcp => mcp::run(),
        Command::UpdateCheck => update::refresh().await,
    }
}

fn failed(error: &anyhow::Error, json: bool) {
    let Some(refused) = error.downcast_ref::<Refused>() else {
        return output::note(&format!("Error: {error:#}"));
    };
    if json && !refused.body.is_null() {
        if let Err(error) = output::print(&refused.text) {
            output::note(&format!("Error: {error:#}"));
        }
        return;
    }
    output::note(&format!("Error: {refused} ({})", refused.code));
    output::note(&format!("Next: {}", refused.next()));
    if let Some(id) = &refused.request_id {
        output::note(&format!("Request id: {id}"));
    }
}
