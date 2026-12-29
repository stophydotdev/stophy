# Working on Stophy

This repository contains the public clients, integrations, skills, and docs. The API runs at `https://api.stophy.dev`. Its source lives elsewhere. The [MCP server](https://github.com/stophydotdev/mcp) has its own repository.

## Find the right files

| Change | Start here |
| --- | --- |
| CLI command | [apps/cli/src](./apps/cli/src) has one Rust file per command. The npm package is `@stophy/cli`. |
| TypeScript SDK | [packages/typescript/src](./packages/typescript/src) ships as `stophy` on npm. |
| Python SDK | [packages/python/src/stophy](./packages/python/src/stophy) ships as `stophy` on PyPI. |
| Vercel AI SDK tools | [packages/ai-sdk](./packages/ai-sdk) ships as `@stophy/ai-sdk`. |
| LangChain tools | [packages/langchain](./packages/langchain) ships as `langchain-stophy`. |
| Dify plugin | [packages/dify](./packages/dify) contains the Marketplace plugin. |
| Agent skills | Keep one folder per skill in [skills](./skills). The installer looks for this directory at the repository root. |
| Documentation | Read [apps/docs/AGENTS.md](./apps/docs/AGENTS.md) before editing the Mintlify site. |

Keep the installers in `apps/cli/scripts/`. The website still redirects to `cli/scripts/install.sh` and `cli/scripts/install.ps1` on `main`. Keep those copies identical until the website uses the new paths.

## Change an API method

1. Verify the request, response, and errors against the live API. Keep examples and field names consistent with what it returns.
2. Update both SDKs by hand. In `packages/typescript/src`, edit `types.ts` and `client.ts`. In `packages/python/src/stophy`, edit `types.py`, `client.py`, and `client_async.py`.
3. Check whether the CLI, integrations, skills, and docs expose the method. Update the affected examples and tests.

Never retry a request that may have incurred a charge. Keep secrets out of examples, logs, and test fixtures. Use small functions and clear names instead of code comments.

## Check your change

Run `bun install --frozen-lockfile` once at the repository root. Run the relevant checks below in the directory you changed.

| Directory | Commands |
| --- | --- |
| `apps/cli` | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` |
| `packages/python`, `packages/langchain`, or `packages/dify` | `uv sync --locked`, `uv run ruff check .`, `uv run ruff format --check .`, and `uv run pytest`. Also run `uv run pyright` for Python and LangChain. |
| `apps/docs` | Run the examples you changed, then run `npx mint@latest validate` and `npx mint@latest broken-links`. |

For a standalone check of `packages/ai-sdk`, first run `bun run build` in `packages/typescript`. Run `bun run check-types` or `bun run test` in the package you want to check. To fix lint and formatting in both packages, run `bun run fix` in `packages/typescript`.

For CLI installer changes, run `bash tests/install.sh` and `pwsh tests/install.ps1` in `apps/cli`.

Finish with `bun run check` once at the root. It lints, builds, typechecks, and tests the TypeScript packages and runs the CLI launcher tests. Rust, Python, and docs checks run separately.

## Release a change

When package manifests change on `main`, [publish.yml](./.github/workflows/publish.yml) releases the npm packages, CLI binaries on GitHub, and the Python SDK on PyPI. LangChain uses [pypi.yml](./.github/workflows/pypi.yml) and the `pypi` environment. Both workflows skip published versions.

- **npm.** Run `bun run changeset` at the root with your change. When preparing a release, run `bun run version` and merge the version changes. For the CLI, match the version in `apps/cli/package.json`, `Cargo.toml`, and `Cargo.lock` before merging.
- **PyPI.** Update `pyproject.toml` and `uv.lock` in the package. For the Python SDK, also update `packages/python/src/stophy/__init__.py`.
- **Dify.** Submit a pull request to [langgenius/dify-plugins](https://github.com/langgenius/dify-plugins).
- **Docs.** Merging to `main` publishes the site.

The `publish` job has permission to publish as Stophy. It must only publish artifacts built by earlier jobs. Never check out source code, install dependencies, or run builds in that job.
