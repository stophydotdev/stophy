# Stophy for LangChain

Search the web and read pages as Markdown from a LangChain agent or a Python script. You can call each tool directly with `invoke`.

## Install

Use Python 3.10 or later.

```bash
pip install langchain-stophy
```

[Create a Stophy API key](https://stophy.dev/dashboard/api-keys). In Bash, run the following command, paste your key, and press Enter. The key stays hidden while you type.

```bash
read -rs STOPHY_API_KEY && export STOPHY_API_KEY
```

Keep this terminal open for both examples.

## Preview a page without a model

Save this as `preview.py` and run `python preview.py`.

```python
from langchain_stophy import StophyReadPage

part = StophyReadPage(handle_tool_error=False).invoke(
    {
        "url": "https://www.iana.org/help/example-domains",
        "max_chars": 19,
    }
)
print(part["markdown"])
print(part.get("next_start"))
```

```text
# Example Domains

18
```

`StophyReadPage` returns up to 40,000 characters by default. This preview stops at whitespace before the 19-character limit. To continue, pass the same URL with `start` set to `next_start` (18 here). Stop when `next_start` is absent. Each part is a [separate paid read](https://docs.stophy.dev/pricing).

## Let an agent find the source

Install the OpenAI integration and set `OPENAI_API_KEY` for this example.

```bash
pip install langchain langchain-openai
read -rs OPENAI_API_KEY && export OPENAI_API_KEY
```

Save this as `agent.py` and run `python agent.py`.

```python
from langchain.agents import create_agent
from langchain_stophy import StophyReadPage, StophyWebSearch

agent = create_agent(
    "openai:gpt-5-mini",
    tools=[StophyWebSearch(), StophyReadPage()],
)
question = (
    "Find IANA's example domains page. Can I register example.com? "
    "Quote the answer and link to the page."
)
result = agent.invoke({"messages": [{"role": "user", "content": question}]})
print(result["messages"][-1].content)
```

The last message contains the agent's answer. Check the quote against [IANA's page](https://www.iana.org/help/example-domains).

## Choose tools

| Tool | What it returns |
| --- | --- |
| `StophyWebSearch` | Ranked web results with URLs, titles, and descriptions |
| `StophyReadPage` | Page text as Markdown |
| `StophyRedditSearch` | Reddit posts with scores and comment counts |
| `StophyPlaceSearch` | Google Maps listings with ratings, review counts, and hours |
| `StophyProductSearch` | Amazon products with prices, ratings, and links |
| `StophyJobSearch` | LinkedIn jobs with company, location, and salary when listed |
| `StophyHomeSearch` | Zillow listings with prices, bedrooms, and bathrooms |

For other sites, use `find_tools` and `tool` in the [Python SDK](https://docs.stophy.dev/python#find-a-site-tool).

## Share a client across tools

Use `StophyToolkit` to share one connection pool. Keep the toolkit open while its tools are in use.

```python
from langchain_stophy import StophyToolkit

with StophyToolkit() as toolkit:
    for tool in toolkit.get_tools():
        print(tool.name)
```

Outside a `with` block, call `toolkit.close()` when you finish. Create a new toolkit if `STOPHY_API_KEY` or `STOPHY_BASE_URL` changes.

## Handle errors

By default, an agent receives a `ToolMessage` with the API's error message. For direct calls, set `handle_tool_error=False` to raise `ToolException` on a Stophy error. The [Python SDK](https://docs.stophy.dev/python#errors) handles retries. If the response never arrived, [check the charge](https://docs.stophy.dev/api-reference/errors#when-a-charge-is-not-known) before making another request.

[Integration guide](https://docs.stophy.dev/langchain) · [MIT license](https://github.com/stophydotdev/stophy/blob/main/LICENSE)
