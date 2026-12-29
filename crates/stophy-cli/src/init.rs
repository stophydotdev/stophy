use std::{
    io::{self, IsTerminal, Write},
    process::{Command, Stdio},
};

use anyhow::{Result, bail};
use clap::Args;
use serde_json::{Value, json};

use crate::{config::Config, login, output::note};

const HEADER: &str = "Authorization: Bearer <your key>";
const NPX: &str = if cfg!(windows) { "npx.cmd" } else { "npx" };

#[derive(Args)]
pub struct Init {
    #[arg(long, help = "Run every step without asking")]
    all: bool,
    #[arg(
        long,
        value_name = "NAME",
        help = "Set up one agent, like claude-code or codex"
    )]
    agent: Option<String>,
    #[arg(long, help = "Don't sign in")]
    skip_auth: bool,
    #[arg(long, help = "Don't install the skills")]
    skip_skills: bool,
    #[arg(long, help = "Don't add the MCP server")]
    skip_mcp: bool,
    #[arg(long, hide = true)]
    browser: bool,
}

impl Init {
    pub async fn run(self) -> Result<()> {
        let mut failed = Vec::new();
        if !self.skip_auth
            && !login::signed_in().await?
            && self.wants("Sign in to Stophy?")?
            && let Err(error) = login::approved(self.browser).await
        {
            failed.push(format!("Sign in: {error}"));
        }
        if !self.skip_skills
            && self.wants("Install the Stophy skills?")?
            && let Err(error) = ran(NPX, &self.skills())
        {
            failed.push(format!("Skills: {error}"));
        }
        if !self.skip_mcp
            && let Err(error) = self.mcp()
        {
            failed.push(format!("MCP server: {error}"));
        }
        if !failed.is_empty() {
            bail!("Setup did not finish. {}", failed.join(" "));
        }
        note("Done. Try `stophy search \"latest bun release\"`.");
        Ok(())
    }

    fn wants(&self, question: &str) -> Result<bool> {
        if self.all || !io::stdin().is_terminal() {
            return Ok(true);
        }
        eprint!("{question} [Y/n] ");
        io::stderr().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        Ok(!answer.trim().to_lowercase().starts_with('n'))
    }

    fn skills(&self) -> Vec<&str> {
        let mut args = vec!["-y", "skills", "add", "stophydotdev/stophy"];
        if let Some(agent) = &self.agent {
            args.extend(["--agent", agent]);
        }
        if self.all {
            if self.agent.is_none() {
                args.extend(["--agent", "*"]);
            }
            args.extend(["--skill", "*", "--yes", "--global"]);
        }
        args
    }

    fn mcp(&self) -> Result<()> {
        let agent = self.agent.as_deref().unwrap_or("claude-code");
        let claude = matches!(agent, "claude-code" | "claude");
        let config = Config::load()?;
        let address = format!("{}/mcp", config.origin());
        let add = ["mcp", "add", "--transport", "http", "stophy", &address];
        let installed = Command::new("claude").arg("--version").output().is_ok();
        if let Some(key) = config.key().filter(|_| claude && installed) {
            if self.wants("Add the Stophy MCP server to Claude Code?")? {
                give_claude(&json!({
                    "type": "http",
                    "url": address,
                    "headers": { "Authorization": format!("Bearer {key}") },
                }))?;
            }
        } else if claude {
            note(&format!(
                "For the MCP server, run: claude {} --header \"{}\"",
                add.join(" "),
                HEADER
            ));
        } else if agent == "codex" {
            note(&format!(
                "For the MCP server, run: codex mcp add stophy --url {address} --bearer-token-env-var STOPHY_API_KEY"
            ));
        } else {
            note(&format!(
                "For the MCP server, add {address} to your agent's settings, with the header `{}`.",
                HEADER
            ));
        }
        Ok(())
    }
}

fn give_claude(server: &Value) -> Result<()> {
    let mut claude = Command::new("claude")
        .args(["mcp", "add-json", "stophy", "-"])
        .stdin(Stdio::piped())
        .spawn()?;
    if let Some(mut input) = claude.stdin.take() {
        input.write_all(server.to_string().as_bytes())?;
    }
    if !claude.wait()?.success() {
        bail!(
            "Claude Code did not add it. Update Claude Code. If it has an older Stophy server, run `claude mcp remove stophy`. Then run `stophy init` again."
        );
    }
    Ok(())
}

fn ran(program: &str, args: &[&str]) -> Result<()> {
    match Command::new(program).args(args).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => bail!("`{program} {}` failed.", args.join(" ")),
        Err(error) => bail!("could not run {program}: {error}."),
    }
}
