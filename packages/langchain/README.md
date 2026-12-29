# langchain-stophy

Search, read, and act on the web. These are Stophy tools for [LangChain](https://docs.langchain.com).

## Install

```bash
pip install langchain-stophy
```

## Example

```python
from langchain.agents import create_agent
from langchain_stophy import StophyReadPage, StophyWebSearch

agent = create_agent(
    "openai:gpt-5-mini",
    tools=[StophyWebSearch(), StophyReadPage()],
)
result = agent.invoke(
    {"messages": [{"role": "user", "content": "What changed in the latest Bun release?"}]}
)
print(result["messages"][-1].content)
```

The agent searches, picks a page, reads it and answers. To give an agent every tool below, get them from a `StophyToolkit`. Keep the toolkit open while its tools are in use.

```python
from langchain_stophy import StophyToolkit

with StophyToolkit() as toolkit:
    search = next(tool for tool in toolkit.get_tools() if tool.name == "stophy_web_search")
    print(search.invoke({"query": "bun runtime"}))
```

If you don't use a `with` block, call `toolkit.close()` after the last tool call. A toolkit reads `STOPHY_API_KEY` and `STOPHY_BASE_URL` when you create it. If either changes, close the old toolkit and create a new one.

## Tools

| Tool                  | What the model gets                                   | Price per call             |
| --------------------- | ----------------------------------------------------- | -------------------------- |
| `StophyWebSearch`     | Ranked pages with title, url and description          | $0.001 for each 10 results |
| `StophyReadPage`      | A page as markdown                                    | $0.001                     |
| `StophyRedditSearch`  | Reddit posts with score and comment count             | $0.001                     |
| `StophyPlaceSearch`   | Google Maps places with rating, reviews and hours     | $0.001                     |
| `StophyProductSearch` | Amazon products with price, rating and reviews        | $0.001                     |
| `StophyJobSearch`     | LinkedIn jobs with company, location and salary       | $0.001                     |
| `StophyHomeSearch`    | Zillow homes for sale or rent with price, beds, baths | $0.001                     |

`StophyReadPage` returns a long page in parts of 40,000 characters. Set `max_chars` for smaller ones. When a reply has `next_start`, send it as `start` to get the next part. Each part is a new paid read.

The five site tools each run one Stophy site tool and return its data. An empty list or an error costs nothing.

## API key

Each tool reads `STOPHY_API_KEY` from the environment, or takes `api_key`. Every tool needs a key. Get a key at [stophy.dev/signup](https://stophy.dev/signup).

## Errors and retries

When a call fails, the tool returns the API's message as an error `ToolMessage`, so the agent can read it and recover. The tools call the [`stophy`](https://pypi.org/project/stophy/) client, which tries again only when that can't charge you twice.

## Every other source

Stophy has more than 100 site tools, for YouTube, TikTok, Booking, the App Store and more. Find one with `find_tools` in the `stophy` SDK and run it with `tool`.

## Docs

- [Python guide](https://docs.stophy.dev/sdks/python) covers the client these tools call.
- [Pricing](https://docs.stophy.dev/account/pricing) lists what each call costs.

## License

MIT
