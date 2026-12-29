# Stophy public packages

Everything people install to use the Stophy API. The API itself is not here.

| Folder              | What it is                                                   | Published as                           |
| ------------------- | ------------------------------------------------------------ | -------------------------------------- |
| `cli`               | The `stophy` command, in Rust. One file per command in `src` | npm `@stophy/cli`, and GitHub releases |
| `sdk/typescript`    | The TypeScript client                                        | npm `stophy`                           |
| `sdk/python`        | The Python client                                            | PyPI `stophy`                          |
| `sdk/ai-sdk`        | Tools for the Vercel AI SDK                                  | npm `@stophy/ai-sdk`                   |
| `sdk/langchain`     | Tools for LangChain                                          | PyPI `langchain-stophy`                |
| `integrations/dify` | The Dify plugin                                              | Dify Marketplace                       |
| `skills`            | One folder per agent skill                                   | `npx skills add stophydotdev/stophy`   |
| `docs`              | The docs site. Read `docs/AGENTS.md` first                   | docs.stophy.dev                        |
| `scripts`           | Checks and lint rules for this repo                          |                                        |

The plugin files for Claude Code, Cursor and Gemini CLI must stay at the top level. The MCP server is hosted, so it has no code here.

## Check a change

Run `bun install` once, then `bun run check` for lint, format and text. `bun run fix` fixes what it can. Then, for the folder you changed:

| Folder                         | Run there                                                                                        |
| ------------------------------ | ------------------------------------------------------------------------------------------------ |
| `cli`                          | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` |
| `sdk/typescript`, `sdk/ai-sdk` | `bun run check-types`, `bun run test`                                                            |
| `sdk/python`, `sdk/langchain`  | `uv run ruff check src tests`, `uv run pyright`, `uv run pytest`                                 |
| `integrations/dify`            | `uv run ruff check .`, `uv run pytest`                                                           |

`sdk/ai-sdk` uses the built TypeScript client, so run `bun run build` in `sdk/typescript` first.

## Release

Merging to `main` publishes every package whose version is new.

- **npm packages:** add a changeset with `bun run changeset`. Merging the "version packages" pull request publishes. For the CLI, set the same version in `cli/Cargo.toml` and `Cargo.lock` in that pull request.
- **`stophy` for Python:** change the version in `pyproject.toml`, `uv.lock` and `src/stophy/__init__.py`.
- **`langchain-stophy`:** change the version, merge, then push the tag `langchain-stophy-v<version>`.
- **Dify:** open a pull request on `langgenius/dify-plugins`.
- **Skills:** raise the version in the three plugin files. A check fails if you forget.
- **Docs:** merging publishes them.

## Rules

- Every fact must match the live API at `https://api.stophy.dev`.
- No comments in code. Names and small functions say what the code does.
- `stophy.dev/install` reads `cli/scripts/install.sh` and `install.ps1` from `main`. Don't move them.
