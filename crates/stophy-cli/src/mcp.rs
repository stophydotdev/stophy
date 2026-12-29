use anyhow::{Result, bail};

pub fn run() -> Result<()> {
    bail!(
        "Stophy's MCP server is now hosted, so there is nothing to run here.
Connect your agent to https://api.stophy.dev/mcp with the header `Authorization: Bearer <your key>`.
Get a key at https://stophy.dev/dashboard/api-keys."
    )
}
