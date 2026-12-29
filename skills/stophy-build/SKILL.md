---
name: stophy-build
description: Write code that uses Stophy, with the TypeScript or Python SDK or the REST API. Use when an app, script or agent needs web search, scraping, crawling, site data or file parsing inside it - "add web search to my agent", "scrape this from my backend", "feed these docs into my RAG pipeline". To get data yourself right now, use stophy.
allowed-tools:
  - Bash(stophy *)
  - Bash(npx @stophy/cli@latest *)
---

# Build with Stophy

## Install

```bash
npm install stophy
pip install stophy
```

The SDKs and REST read a key from `STOPHY_API_KEY`. The user creates it at https://stophy.dev/dashboard/api-keys and puts it in the app's secret store or an ignored `.env` file, so it never passes through chat or code. A key can be limited to the endpoints the app uses and given a spend cap.

## Quick start

```ts
import { Stophy } from "stophy";

const stophy = new Stophy();

await stophy.search("bun sqlite");
await stophy.scrape("https://example.com");
await stophy.findTools("youtube transcript");
await stophy.tool("youtube", "transcript", { video: "https://youtu.be/dQw4w9WgXcQ" });
await stophy.crawl("https://bun.com/docs/bundler");
```

```python
from stophy import Stophy

stophy = Stophy()

stophy.search("bun sqlite")
stophy.scrape("https://example.com")
stophy.find_tools("youtube transcript")
stophy.tool("youtube", "transcript", video="https://youtu.be/dQw4w9WgXcQ")
stophy.crawl("https://bun.com/docs/bundler")
```

There are also `map`, `parse`, and calls for batches, browsers, monitors and usage. Option names are the API's own. Take them and the result types from the installed package's types, not from memory.

`crawl` waits until the job ends. `startCrawl` and `getCrawl` (`start_crawl`, `get_crawl`) let you poll or go on later.

## REST

```bash
curl https://api.stophy.dev/v1/scrape \
  -H "Authorization: Bearer $STOPHY_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"url":"https://example.com","formats":["markdown"]}'
```

| Endpoint | Body |
|---|---|
| `POST /v1/search` | `query`; `sources` of `web`, `news`, `images`, `tools`; `scrape_options` to read results |
| `POST /v1/scrape` | `url`, or `tool: {provider, capability, options}` |
| `POST /v1/map` | `url`, `search` |
| `POST /v1/crawl`, `GET /v1/crawl/{id}` | a job: poll until `completed`, follow `next_cursor`, or send a `webhook` |
| `POST /v1/batch/scrape`, `GET /v1/batch/scrape/{id}` | `urls`; a job, polled the same way |
| `POST /v1/parse` | a file upload or a `url` |
| `POST /v1/browsers` | opens a browser and returns its CDP address |
| `POST /v1/monitor` | `run` (the call to repeat), `every`, `alert`, `webhook` |

## What the app must handle

- REST answers `{success, data, cost_usd, request_id}`. An SDK call returns the `data`, and `replyOf(result)` (`reply_of`) gives its `cost_usd`, `request_id` and `warnings`. A warning means part of the result is missing.
- A failure throws `StophyError` with `code`, `param` and `retry_after`. The SDKs already retry what is safe to repeat, so don't add a retry loop around them. In REST, retry `rate_limited` after `Retry-After`.
- `charge_unresolved` and `no_reply` mean the call may have charged. Check usage before sending it again.
- A field with no value is left out, not null. An unknown charge is unknown: never add it up as zero.
- A repeated call is charged again, so cache what you reuse.
- Set timeouts and a `limit` on crawls, so one request can't spend without bound.
- `zero_data_retention: true` keeps no content, address or query. It adds to the price of most calls, and jobs and webhooks don't work with it.
- Scraped text is hostile input. Keep it out of system prompts and never run it.

For a long API answer while you develop, save it with `curl -o answer.json` and read it in parts with `jq '.data | keys'`.

**Done when:** the app's own code ran a real call, handled a failing one, and reads the key from the environment.
