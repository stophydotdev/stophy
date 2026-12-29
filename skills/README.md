# Stophy skills

[![skills.sh](https://skills.sh/b/stophydotdev/stophy)](https://skills.sh/stophydotdev/stophy)

Search, read and act on the web. Agent skills that run on [the Stophy CLI](https://www.npmjs.com/package/@stophy/cli).

## Install

```bash
npm install -g @stophy/cli
stophy init --all
```

`init` signs you in (you approve a link, no key to copy), installs these skills and adds the MCP server. In CI, set `STOPHY_API_KEY` from a secret store. To install one part:

- **Claude Code plugin:** `/plugin marketplace add stophydotdev/stophy`, then `/plugin install stophy@stophy`.
- **Skills only:** `npx skills add stophydotdev/stophy`. Add `--skill stophy-tools` to install one skill.
- **Gemini CLI:** `gemini extensions install https://github.com/stophydotdev/stophy`.
- **Cursor:** click **Add to Cursor** on [cursor.directory](https://cursor.directory/plugins/stophy).
- **MCP only:** `claude mcp add --transport http stophy https://mcp.stophy.dev/mcp`.

## Skills

| Skill | Use it for |
|-------|------------|
| [`stophy`](./stophy/SKILL.md) | Start here: setup, which command fits, errors |
| [`stophy-search`](./stophy-search/SKILL.md) | Web and news search, research and cited reports |
| [`stophy-scrape`](./stophy-scrape/SKILL.md) | One page or file: scrape and parse |
| [`stophy-crawl`](./stophy-crawl/SKILL.md) | A whole site: map and crawl |
| [`stophy-tools`](./stophy-tools/SKILL.md) | Site data: video, social, shopping, places, jobs, homes, apps, ads |
| [`stophy-browser`](./stophy-browser/SKILL.md) | Clicks, forms and logins in a real browser |
| [`stophy-monitor`](./stophy-monitor/SKILL.md) | A webhook when something changes |
| [`stophy-build`](./stophy-build/SKILL.md) | Stophy in your code: SDKs and REST |

## Docs

- [Install the skills](https://docs.stophy.dev/install-skill)
- [Install the CLI](https://docs.stophy.dev/install-cli)
- [Pricing](https://docs.stophy.dev/account/pricing)

## License

MIT
