use std::{
    io::{self, IsTerminal, Write},
    process::Command,
};

use anyhow::{Result, bail};
use clap::Args;

use crate::{login, output::note};

const MCP: &str = "https://mcp.stophy.dev/mcp";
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
        let args = ["mcp", "add", "--transport", "http", "stophy", MCP];
        let installed = Command::new("claude").arg("--version").output().is_ok();
        if claude && installed {
            if self.wants("Add the Stophy MCP server to Claude Code?")? {
                ran("claude", &args)?;
            }
        } else if claude {
            note(&format!(
                "For the MCP server, run: claude {}",
                args.join(" ")
            ));
        } else if agent == "codex" {
            note(&format!(
                "For the MCP server, run: codex mcp add stophy --url {MCP} && codex mcp login stophy"
            ));
        } else {
            note(&format!(
                "For the MCP server, add {MCP} to your agent's settings."
            ));
        }
        Ok(())
    }
}

fn ran(program: &str, args: &[&str]) -> Result<()> {
    match Command::new(program).args(args).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => bail!("`{program} {}` failed.", args.join(" ")),
        Err(error) => bail!("could not run {program}: {error}."),
    }
}
