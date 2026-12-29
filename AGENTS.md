# Stophy public packages

The SDKs, CLI, MCP server, docs and agent skills for the Stophy API.

- `sdk`: TypeScript (`sdk/packages/typescript`) and Python (`sdk/packages/python`) clients, written by hand. Read `sdk/CONTRIBUTING.md` before changing them.
- `crates/stophy-cli`: the `stophy` binary. One file per command, thin over the API.
- `docs`: the Mintlify site. Read `docs/AGENTS.md` before editing it.
- `skills`: agent skills in `skills/<name>/SKILL.md`. The plugin manifests sit at the repo root.

## Commands

- `bun install` at the root installs every package.
- `bun run check` runs oxlint and the oxfmt check on every package. `bun run fix` fixes what it can.
- SDK: `cd sdk && bun run check && bun run test`.
- Rust: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` and `cargo test --locked --workspace`.

## Rules

- Never hand-edit the generated docs pages listed in `docs/AGENTS.md`.
- Every fact must match the live API at `https://api.stophy.dev`.
- No comments in code. Names and small functions say what the code does.
- A change to a package that users install gets a changeset: `bun run changeset`.
