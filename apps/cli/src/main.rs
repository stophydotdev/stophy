mod api;
mod body;
mod browser;
mod config;
mod crawl;
mod help;
mod init;
mod login;
mod logout;
mod map;
mod mcp;
mod monitor;
mod output;
mod parse;
mod part;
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
  stophy search \"stripe api changelog\" --limit 5
  stophy scrape https://example.com
  stophy tool youtube
  stophy tool youtube transcript --video https://youtu.be/dQw4w9WgXcQ

Run `stophy <command> --help` for its options and examples.";

#[derive(Parser)]
#[command(
    name = "stophy",
    bin_name = "stophy",
    version,
    about = "Search, read and act on the web from your terminal or any coding agent.",
    override_usage = "stophy <command> [options]",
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
    #[command(
        about = "Search the web, news and images, and read the results",
        before_help = help::SEARCH,
        after_help = help::SEARCH_EXAMPLES,
        help_template = help::COMMAND
    )]
    Search(search::Search),
    #[command(
        about = "Turn any URL into markdown, JSON, links or a screenshot",
        before_help = help::SCRAPE,
        after_help = help::SCRAPE_EXAMPLES,
        help_template = help::COMMAND
    )]
    Scrape(scrape::Scrape),
    #[command(
        about = "Read a whole site or section into markdown",
        before_help = help::CRAWL,
        after_help = help::CRAWL_EXAMPLES,
        help_template = help::COMMAND
    )]
    Crawl(crawl::Crawl),
    #[command(
        about = "List every URL found on a site, or only those that match your words",
        before_help = help::MAP,
        after_help = help::MAP_EXAMPLES,
        help_template = help::COMMAND
    )]
    Map(map::Map),
    #[command(
        about = "Turn a PDF, Word, Excel or PowerPoint file into markdown or JSON",
        before_help = help::PARSE,
        after_help = help::PARSE_EXAMPLES,
        help_template = help::COMMAND
    )]
    Parse(parse::Parse),
    #[command(
        about = "Get data from YouTube, Reddit, Amazon, Google Maps and more",
        before_help = help::TOOL,
        after_help = help::TOOL_EXAMPLES,
        help_template = help::COMMAND
    )]
    Tool(tool::Tool),
    #[command(
        about = "Open a cloud browser to log in, click, type and fill in forms",
        before_help = help::BROWSER,
        after_help = help::BROWSER_EXAMPLES,
        help_template = help::COMMAND
    )]
    Browser(browser::Browser),
    #[command(
        about = "Watch a page, search or price, and call a webhook when it changes",
        before_help = help::MONITOR,
        after_help = help::MONITOR_EXAMPLES,
        help_template = help::COMMAND
    )]
    Monitor(monitor::Monitor),
    #[command(about = "Add Stophy to Claude Code, Codex, Cursor and other agents")]
    Init(init::Init),
    #[command(about = "Sign in to Stophy")]
    Login(login::Login),
    #[command(about = "Sign out")]
    Logout,
    #[command(about = "Check your key and balance")]
    Status,
    #[command(about = "See what you spent in the last 30 days")]
    Usage(usage::Usage),
    #[command(hide = true, about = "Find site tools and their options (free)")]
    Tools(tools::Tools),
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
