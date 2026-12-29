# Stophy for TypeScript

Search, read, and act on the web. This is the typed Stophy client for TypeScript and JavaScript.

## Install

```bash
npm install stophy
```

It needs Node 20.3 or newer, Bun or Deno. Get a key at [stophy.dev/signup](https://stophy.dev/signup) and set it as `STOPHY_API_KEY`.

## Example

```ts
import { Stophy } from "stophy";

const stophy = new Stophy();

const page = await stophy.scrape("https://example.com");
console.log(page.markdown, page.metadata.title);

const { web = [] } = await stophy.search("web scraping api", { limit: 5 });
console.log(web.map((result) => result.url));
```

Each method returns the data itself. Options and fields have the same names as in the API, like `only_main_content`.

## Methods

| Method                                                                          | What it does                                          |
| ------------------------------------------------------------------------------- | ----------------------------------------------------- |
| `scrape(url, options)`                                                          | Read one page                                         |
| `search(query, options)`                                                        | Search the web, news and images                       |
| `findTools(words)`                                                              | Find site tools and their options. Free               |
| `tool(provider, capability, options)`                                           | Run a site tool                                       |
| `map(url, options)`                                                             | List a site's links                                   |
| `parse(source, options)`                                                        | Turn a file into markdown, from a link or a `File`    |
| `crawl(url, options)`                                                           | Read a site's pages and wait for all of them          |
| `startCrawl`, `getCrawl`, `waitCrawl`, `cancelCrawl`                            | The same crawl, one step at a time                    |
| `batchScrape(urls, options)`                                                    | Read a list of pages and wait for all of them         |
| `startBatchScrape`, `getBatchScrape`, `waitBatchScrape`, `cancelBatchScrape`    | The same batch, one step at a time                    |
| `createBrowser`, `act`, `getBrowser`, `listBrowsers`, `stopBrowser`             | Drive a real browser                                  |
| `createMonitor`, `getMonitor`, `listMonitors`, `updateMonitor`, `deleteMonitor` | Get a webhook when a page, a tool or a search changes |
| `usage(options)`, `receipt(id)`                                                 | Your balance and spending, or what one call cost      |
| `request(method, path, body)`                                                   | Call any other endpoint, like `/v1/profiles`          |

## Site tools

A site tool gets clean data from one site. Find it once, then call it by name:

```ts
const [tool] = await stophy.findTools("youtube transcript");
console.log(tool?.provider, tool?.capability, tool?.options);

const transcript = await stophy.tool("youtube", "transcript", { video: "dQw4w9WgXcQ" });
```

A list comes in `items`. When there is more, send `next_cursor` back as the option `cursor`.

## What a call cost

`replyOf(result)` gives the rest of the reply: `cost_usd`, `request_id` and `warnings`. Give it the object a method returned, not a copy of it.

```ts
import { replyOf } from "stophy";

const page = await stophy.scrape("https://example.com");
const { cost_usd, request_id, warnings } = replyOf(page);
```

`cost_usd` is 0 for a free call, and missing where the API gives no cost, like `usage`. A crawl, a batch and a browser show their own cost in `total_cost_usd`.

## Crawl and batch

```ts
const job = await stophy.crawl("https://example.com", { limit: 20 }, { waitTimeoutMs: 600_000 });
for (const page of job.items) {
  console.log(page.error ? page.error.message : page.markdown);
}
```

`crawl` returns when the job ends, whatever way it ends, so read `job.status`. If the wait runs out, after 15 minutes by default, it throws `wait_timeout`. The job goes on: wait again with `waitCrawl(error.job_id)`.

## Webhooks

`readWebhook` checks that a webhook came from Stophy, and gives you its event. Pass the raw body, the `Stophy-Signature` header, and the signing secret from your [dashboard](https://stophy.dev). If the signature is wrong or more than 5 minutes old, it throws `invalid_signature`.

```ts
import { readWebhook } from "stophy";

export async function POST(request: Request) {
  const signature = request.headers.get("stophy-signature");
  const secret = process.env.STOPHY_WEBHOOK_SECRET ?? "";
  const event = await readWebhook(await request.text(), signature, secret);
  if (event.type === "monitor.alert") console.log(event.changes);
  return new Response();
}
```

An event can come twice. `event_id` tells you which ones you have seen.

## Errors

A failed call throws a `StophyError` with `code`, `message`, `status`, and `request_id`, `param` and `retry_after` (in seconds) when there is one. `code` is the API's own code, or one of these:

| Code                | What happened                                                         |
| ------------------- | --------------------------------------------------------------------- |
| `connection_failed` | We could not reach Stophy. Nothing was sent.                          |
| `no_reply`          | The call was sent, but the answer was lost. It may have been charged. |
| `wait_timeout`      | The wait ran out. The job in `job_id` goes on.                        |

The client tries again, twice by default, only when that can't charge you twice: after `rate_limited`, `upstream_unavailable` or `connection_failed`, and for calls that only read. It never repeats browser steps that may have run. `request` repeats only a `GET`, or a call that never ran.

## Settings

`new Stophy({ apiKey, baseUrl, timeoutMs, maxRetries, fetch })`. `timeoutMs` is for each try, 250,000 by default, which is longer than the API's own limits. Methods take `{ signal }` last, to cancel a call.

## License

MIT
