# Stophy for Python

Search the web, turn a URL into Markdown or JSON, and crawl a site with the [Stophy API](https://docs.stophy.dev). The SDK includes sync and async clients for Python 3.9 or later.

## Installation

```bash
pip install stophy
```

## Read a page

[Create an API key](https://stophy.dev/dashboard/api-keys). Set `STOPHY_API_KEY` in your shell or put it in a local `.env` file that you keep out of Git.

```dotenv
STOPHY_API_KEY=st_your_api_key
```

Save this as `example.py`. The client reads the key from the process environment.

```python
from stophy import Stophy

with Stophy() as stophy:
    page = stophy.scrape("https://www.iana.org/help/example-domains")
    print(page["markdown"].splitlines()[0])
```

Run `python example.py` if you exported the key. To load `.env` with [uv](https://docs.astral.sh/uv/), run the following command.

```bash
uv run --env-file .env --with stophy example.py
```

The first line of Markdown is `# Example Domains`. Each example below runs on its own.

## Search one site

Use `include_domains` to find PostgreSQL's own release notes. The SDK returns a typed dictionary.

```python
from stophy import Stophy

with Stophy() as stophy:
    results = stophy.search(
        "PostgreSQL 18 release notes",
        include_domains=["postgresql.org"],
        limit=3,
    )
    for result in results.get("web", []):
        print(result["title"], result["url"])
```

## Find images

`image` is the direct image URL. Use `url` to link back to the source page.

```python
from stophy import Stophy

with Stophy() as stophy:
    results = stophy.search("James Webb Carina Nebula", sources=["images"], limit=3)
    for result in results.get("images", []):
        print(result["image"], result["url"])
```

## Get a video transcript

Use `stophy.find_tools("youtube transcript")` to look up the available options. When you know the provider and capability, call the tool directly.

```python
from stophy import Stophy

with Stophy() as stophy:
    transcript = stophy.tool("youtube", "transcript", video="jNQXAC9IVRw")
    print(transcript["text"])
```

## Read a page asynchronously

`AsyncStophy` has the same methods as `Stophy`. The context manager closes the client when the block ends.

```python
import asyncio
from stophy import AsyncStophy


async def main():
    async with AsyncStophy() as stophy:
        page = await stophy.scrape("https://www.iana.org/help/example-domains")
        print(page["metadata"]["title"])


asyncio.run(main())
```

## Read multiple pages

Use [batch_scrape](https://docs.stophy.dev/crawl#read-a-list-of-links) for a list of URLs. Use [crawl](https://docs.stophy.dev/crawl) to follow links from a starting page. Both wait for the job to finish. Check each item for an error before using its contents.

```python
from stophy import Stophy

with Stophy() as stophy:
    batch = stophy.batch_scrape([
        "https://www.postgresql.org/docs/17/release-17.html",
        "https://www.postgresql.org/docs/18/release-18.html",
    ])
    for item in batch["items"]:
        print(item["error"]["message"] if "error" in item else item["metadata"]["title"])
```

## Handle errors

Catch `StophyError` and check `code`. For invalid input, `param` identifies the field to fix.

- If a wait times out, the job continues. Pass `error.job_id` to `wait_crawl` or `wait_batch_scrape` to resume.
- If the response never arrives, [check the receipt](https://docs.stophy.dev/api-reference/errors#when-a-charge-is-not-known) before repeating the request.
- To inspect warnings and the request ID after a successful scrape, import `reply_of` from `stophy` and pass it the original `page` dictionary.

See the [Python guide](https://docs.stophy.dev/python) for client settings, the [method list](https://docs.stophy.dev/sdks#methods) for browsers and monitors, and [webhooks](https://docs.stophy.dev/webhooks#check-the-signature) for signature verification.

## License

MIT
