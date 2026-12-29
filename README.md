<p align="center">
  <a href="https://stophy.dev">
    <img src="./assets/logo.svg" width="80" height="80" alt="Stophy logo" />
  </a>
</p>

<h1 align="center">Stophy</h1>

<p align="center"><strong>Search the web, turn pages into Markdown or JSON, and control a browser.</strong></p>

<p align="center">
  <a href="https://www.npmjs.com/package/stophy"><img src="https://img.shields.io/npm/v/stophy?label=npm&color=000" alt="npm version" /></a>
  <a href="https://pypi.org/project/stophy/"><img src="https://img.shields.io/pypi/v/stophy?label=pypi&color=000" alt="PyPI version" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-000" alt="MIT license" /></a>
  <a href="https://x.com/stophydotdev"><img src="https://img.shields.io/badge/follow-@stophydotdev-000?logo=x" alt="Follow on X" /></a>
</p>

<p align="center">
  <a href="https://stophy.dev"><strong>Website</strong></a> ·
  <a href="https://docs.stophy.dev">Docs</a> ·
  <a href="https://docs.stophy.dev/api-reference/introduction">API reference</a> ·
  <a href="https://docs.stophy.dev/pricing">Pricing</a> ·
  <a href="https://stophy.dev/dashboard/api-keys">Get an API key</a>
</p>

## Find a page and read it

Can you register `example.com`? Ask Stophy to search IANA's website and read the first result.

Install the [CLI](./apps/cli) and sign in. Before you approve, check that the code in your browser matches the one in your terminal.

```bash
npm install -g @stophy/cli
stophy login
```

Use `--read` to include the page text below the source URL. The search and one standard page read [cost $0.002](https://docs.stophy.dev/pricing).

```bash
stophy search "IANA example domains" --include-domains iana.org --limit 1 --read
```

The first result links to [IANA's Example Domains page](https://www.iana.org/help/example-domains). Here's what it says about registering these domains.

> They are not available for registration or transfer.

## Read a URL in your app

If you already have the URL, call `scrape` directly. [Create an API key](https://stophy.dev/dashboard/api-keys) and [set `STOPHY_API_KEY` in your terminal](https://docs.stophy.dev/quickstart). Both SDKs read it automatically.

### TypeScript and JavaScript

Run `npm install stophy`. Save this as `example.mjs` and run `node example.mjs` with Node.js 20.3 or later.

```js
import { Stophy } from "stophy";

const stophy = new Stophy();
const page = await stophy.scrape("https://www.iana.org/help/example-domains");
console.log(page.markdown);
```

### Python

Run `pip install stophy`. Save this as `example.py` and run `python example.py` with Python 3.9 or later.

```python
from stophy import Stophy

stophy = Stophy()
page = stophy.scrape("https://www.iana.org/help/example-domains")
print(page["markdown"])
```

Both examples print the Markdown starting with `# Example Domains`. For the same request over HTTP, see [Scrape](https://docs.stophy.dev/scrape).

## Choose a tool

| What you want to do | Where to start |
| --- | --- |
| Find web pages, news, or images | [Search](https://docs.stophy.dev/search) |
| Extract product fields as JSON or take a screenshot | [Scrape](https://docs.stophy.dev/scrape) |
| List the URLs on a site | [Map](https://docs.stophy.dev/map) |
| Read a documentation site or a list of URLs | [Crawl and batch scrape](https://docs.stophy.dev/crawl) |
| Extract text and tables from a PDF, scan, or Office file | [Parse](https://docs.stophy.dev/parse) |
| Get a YouTube transcript or find Reddit posts | [Site tools](https://docs.stophy.dev/site-tools) |
| Sign in, fill out a form, or download a file | [Browsers](https://docs.stophy.dev/browsers) |
| Get a webhook when a price drops | [Monitors](https://docs.stophy.dev/monitors) |

## Connect an agent

| Integration | Setup |
| --- | --- |
| [ChatGPT, Claude, and other MCP clients](https://docs.stophy.dev/install-mcp) | Add `https://mcp.stophy.dev/mcp` and sign in with OAuth. |
| [Coding agent skills](./skills) | Run `npx skills add stophydotdev/stophy` after you set up the CLI. |
| [Vercel AI SDK](./packages/ai-sdk) | `npm install @stophy/ai-sdk ai zod` |
| [LangChain](./packages/langchain) | `pip install langchain-stophy` |
| [Dify](./packages/dify) | Install Stophy from the Marketplace and authorize it with your API key. |

## Contribute

This repository contains the [TypeScript SDK](./packages/typescript), [Python SDK](./packages/python), [CLI](./apps/cli), integrations, skills, and [documentation](./apps/docs). The [MCP server](https://github.com/stophydotdev/mcp) lives in a separate repository.

For a small fix, open a pull request. For a larger change, [open an issue](https://github.com/stophydotdev/stophy/issues/new) first. See [AGENTS.md](./AGENTS.md) for the checks to run.
