# Stophy for Python

Search, read, and act on the web. This is the typed Stophy client for Python, with a sync and an async class.

## Install

```bash
pip install stophy
```

Get a key at [stophy.dev/signup](https://stophy.dev/signup) and set it as `STOPHY_API_KEY`.

## Example

```python
from stophy import Stophy

stophy = Stophy()

page = stophy.scrape("https://example.com")
print(page["markdown"], page["metadata"].get("title"))

found = stophy.search("web scraping api", limit=5)
print([result["url"] for result in found["web"]])
```

Each method returns the data itself, as a typed dict. Options and fields have the same names as in the API, like `only_main_content`. For async code use `AsyncStophy`: it has the same methods, and you `await` them.

## Methods

| Method                                                                               | What it does                                            |
| ------------------------------------------------------------------------------------ | ------------------------------------------------------- |
| `scrape(url, ...)`                                                                   | Read one page                                           |
| `search(query, ...)`                                                                 | Search the web, news and images                         |
| `find_tools(words)`                                                                  | Find site tools and their options. Free                 |
| `tool(provider, capability, ...)`                                                    | Run a site tool                                         |
| `map(url, ...)`                                                                      | List a site's links                                     |
| `parse(source, ...)`                                                                 | Turn a file into markdown, from a link, `Path` or bytes |
| `crawl(url, ...)`                                                                    | Read a site's pages and wait for all of them            |
| `start_crawl`, `get_crawl`, `wait_crawl`, `cancel_crawl`                             | The same crawl, one step at a time                      |
| `batch_scrape(urls, ...)`                                                            | Read a list of pages and wait for all of them           |
| `start_batch_scrape`, `get_batch_scrape`, `wait_batch_scrape`, `cancel_batch_scrape` | The same batch, one step at a time                      |
| `create_browser`, `act`, `get_browser`, `list_browsers`, `stop_browser`              | Drive a real browser                                    |
| `create_monitor`, `get_monitor`, `list_monitors`, `update_monitor`, `delete_monitor` | Get a webhook when a page, a tool or a search changes   |
| `usage(...)`, `receipt(id)`                                                          | Your balance and spending, or what one call cost        |
| `request(method, path, body)`                                                        | Call any other endpoint, like `/v1/profiles`            |

## Site tools

A site tool gets clean data from one site. Find it once, then call it by name:

```python
tool = stophy.find_tools("youtube transcript")[0]
print(tool["provider"], tool["capability"], tool["options"])

transcript = stophy.tool("youtube", "transcript", video="dQw4w9WgXcQ")
```

A list comes in `items`. When there is more, send `next_cursor` back as `cursor`. Send an option that is a Python word, like `from`, as `**{"from": "2026-01-01"}`.

## What a call cost

`reply_of(result)` gives the rest of the reply: `cost_usd`, `request_id` and `warnings`. Give it the object a method returned, not a copy of it.

```python
from stophy import reply_of

page = stophy.scrape("https://example.com")
print(reply_of(page))
```

`cost_usd` is 0 for a free call, and missing where the API gives no cost, like `usage`. A crawl, a batch and a browser show their own cost in `total_cost_usd`.

## Crawl and batch

```python
job = stophy.crawl("https://example.com", limit=20, wait_timeout=600)
for page in job["items"]:
    print(page["error"]["message"] if "error" in page else page["markdown"])
```

`crawl` returns when the job ends, whatever way it ends, so read `job["status"]`. If the wait runs out, after 900 seconds by default, it raises `wait_timeout`. The job goes on: wait again with `wait_crawl(error.job_id)`.

## Webhooks

`read_webhook` checks that a webhook came from Stophy, and gives you its event. Pass the raw body, the `Stophy-Signature` header, and the signing secret from your [dashboard](https://stophy.dev). If the signature is wrong or more than 5 minutes old, it raises `invalid_signature`.

```python
from stophy import read_webhook

event = read_webhook(body, headers["stophy-signature"], webhook_secret)
if event["type"] == "monitor.alert":
    print(event.get("changes"))
```

An event can come twice. `event_id` tells you which ones you have seen.

## Errors

A failed call raises a `StophyError` with `code`, `message`, `status`, `request_id`, `param` and `retry_after` (in seconds). `code` is the API's own code, or one of these:

| Code                | What happened                                                         |
| ------------------- | --------------------------------------------------------------------- |
| `connection_failed` | We could not reach Stophy. Nothing was sent.                          |
| `no_reply`          | The call was sent, but the answer was lost. It may have been charged. |
| `wait_timeout`      | The wait ran out. The job in `job_id` goes on.                        |

The client tries again, twice by default, only when that can't charge you twice: after `rate_limited`, `upstream_unavailable` or `connection_failed`, and for calls that only read. It never repeats browser steps that may have run. `request` repeats only a `GET`, or a call that never ran.

## Settings

`Stophy(api_key, base_url=..., timeout=250.0, max_retries=2)`. The client's `timeout` is in seconds, for each try. The `timeout` option of a method is the API's own, in milliseconds. Use `with Stophy() as stophy:` or `stophy.close()` to close the connections.

## License

MIT
