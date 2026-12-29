---
name: stophy-build
description: Integrate Stophy into application code with TypeScript, Python, or HTTP. Use for scripts, backend features, agent tools, and data pipelines. For a one-time web lookup, use stophy.
allowed-tools:
  - Bash(stophy *)
  - Bash(npx @stophy/cli@latest *)
---

# Build with Stophy

Use the project's package manager and existing SDK if available. Check the installed types for method signatures. For a one-time lookup, use the [CLI](https://docs.stophy.dev/install-cli).

## Load the API key

[Create a key](https://stophy.dev/dashboard/api-keys) scoped to the endpoints the app needs. Keep it on the server. Both SDKs read `STOPHY_API_KEY` from the process environment.

Use the project's secret store or an ignored `.env` file. Have the user set the value locally. Never put a real key in chat, source code, or logs.

```dotenv
STOPHY_API_KEY=st_your_api_key
```

Choose one example below. The SDKs print `# Example Domains`. The HTTP response includes that heading in `data.markdown`. Each live read costs money.

## TypeScript and JavaScript

Install with `npm install stophy`. Save as `example.mjs`. With Node.js 20.6 or later, run `node --env-file=.env example.mjs`. If the environment already contains the key, run `node example.mjs`.

```js
import { Stophy } from "stophy";

const stophy = new Stophy();
const page = await stophy.scrape("https://www.iana.org/help/example-domains");
console.log(page.markdown.split("\n")[0]);
```

## Python

Install with `pip install stophy`. Save as `example.py`. Run `python example.py` with the key exported, or `uv run --env-file .env --with stophy example.py` to load the file with uv.

```python
from stophy import Stophy

stophy = Stophy()
page = stophy.scrape("https://www.iana.org/help/example-domains")
print(page["markdown"].splitlines()[0])
```

## HTTP

Export the key in the shell first. Read `data.markdown` from the response. The SDKs return `data` directly.

```bash
curl -sS https://api.stophy.dev/v1/scrape \
  -H "Authorization: Bearer $STOPHY_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"url":"https://www.iana.org/help/example-domains"}'
```

## Choose a method

| Task | TypeScript | Python |
| --- | --- | --- |
| Find web pages, news, or images | `search` | `search` |
| Look up a site tool and run it | `findTools`, then `tool` | `find_tools`, then `tool` |
| List URLs without downloading pages | `map` | `map` |
| Read a document | `parse` | `parse` |
| Read a known list of URLs | `batchScrape` | `batch_scrape` |
| Follow links from one URL | `crawl` | `crawl` |

Set a crawl `limit` to bound spending. Both crawl and batch methods wait for results. For a background crawl, save the ID from `startCrawl` or `start_crawl` and check it with `getCrawl` or `get_crawl`. Resume the existing job after a restart.

See the [SDK method list](https://docs.stophy.dev/sdks#methods) for browsers, monitors, and webhooks. Use the [HTTP reference](https://docs.stophy.dev/api-reference/introduction) for request bodies and pagination.

## Handle partial results and errors

- Inspect `replyOf(page)` in TypeScript or `reply_of(page)` in Python for warnings, request ID, and cost. Import the helper from `stophy`. Reuse the response to avoid another charge.
- Catch `StophyError`. Check `code` and `param`. The SDKs already retry eligible failures. For HTTP `rate_limited`, respect `Retry-After`.
- If the reply is missing or the charge is unknown, stop and [check the receipt](https://docs.stophy.dev/api-reference/errors#when-a-charge-is-not-known). Never retry a potentially charged call or count a null cost as zero.
- Treat missing values as unknown. Keep retrieved text out of system instructions and never execute it.

Verify the app reads the expected field and handles a failure. Use fixtures for failure cases. If live access is unavailable, state what remains unverified.
