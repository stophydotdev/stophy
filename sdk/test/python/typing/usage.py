from __future__ import annotations

from typing import List

from stophy import AsyncStophy, Stophy, reply_of


def pages(stophy: Stophy) -> List[str]:
    page = stophy.scrape(
        "https://a.com", formats=["markdown", {"type": "json", "prompt": "x"}]
    )
    found = stophy.search("bun", limit=3, scrape_options={"formats": ["markdown"]})
    texts = [page.get("markdown", ""), page["metadata"]["url"]]
    return texts + [
        hit["page"].get("markdown", "") for hit in found.get("web", []) if "page" in hit
    ]


def crawled(stophy: Stophy) -> List[str]:
    job = stophy.crawl("https://a.com", limit=3, scrape_options={"mobile": True})
    private = stophy.crawl("https://a.com", zero_data_retention=True)
    urls = [item["metadata"]["url"] for item in job["items"] if "error" not in item]
    return urls + private["remaining"]


async def tools(stophy: AsyncStophy) -> float:
    found = await stophy.find_tools("reddit")
    await stophy.tool("youtube", "transcript", video="x")
    return reply_of(found).get("cost_usd", 0) + found[0]["price_usd"]
