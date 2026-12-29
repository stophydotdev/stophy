from __future__ import annotations

import asyncio
import time
from itertools import count
from pathlib import Path
from typing import Any, List, Literal, Mapping, Optional, Union, overload

import httpx
from typing_extensions import Unpack

from . import types as t
from .errors import StophyError
from .transport import (
    BATCH,
    BROWSERS,
    CRAWL,
    LOST,
    MONITORS,
    Call,
    Wait,
    at,
    built,
    client_settings,
    found_tools,
    lost,
    page_call,
    parse_call,
    pause_before_retry,
    raw_call,
    read,
    tool_call,
    usage_call,
)


class AsyncStophy:
    """The Stophy API, for async code. Each method returns the data itself, as a typed dict.

    Options have the API's own names. reply_of(result) gives a call's cost_usd and request_id.
    """

    def __init__(
        self,
        api_key: Optional[str] = None,
        *,
        base_url: Optional[str] = None,
        timeout: float = 250.0,
        max_retries: int = 2,
        transport: Optional[httpx.AsyncBaseTransport] = None,
    ) -> None:
        """Reads STOPHY_API_KEY and STOPHY_BASE_URL when they are not given.

        timeout is in seconds, for each try.
        """
        self._http = httpx.AsyncClient(**client_settings(api_key, base_url), transport=transport)
        self._timeout = timeout
        self._max_retries = max_retries

    async def scrape(self, url: str, **options: Unpack[t.ScrapeOptions]) -> t.Page:
        """Read one page. You get markdown unless you ask for other formats."""
        return await self._send(
            Call("POST", "/v1/scrape", {**options, "url": url}, once="actions" in options)
        )

    async def search(self, query: str, **options: Unpack[t.SearchOptions]) -> t.SearchResults:
        """Search the web, news, images or site tools.

        With scrape_options each result also has its page, in result["page"].
        """
        once = "actions" in options.get("scrape_options", {})
        return await self._send(Call("POST", "/v1/search", {**options, "query": query}, once=once))

    async def find_tools(self, words: str) -> List[t.Tool]:
        """Find site tools, like "youtube transcript". Free."""
        return found_tools(await self.search(words, sources=["tools"]))

    async def tool(
        self,
        provider: str,
        capability: str,
        /,
        *,
        max_age: Optional[int] = None,
        zero_data_retention: bool = False,
        **options: Any,
    ) -> Any:
        """Run a site tool: tool("youtube", "transcript", video="...")."""
        return await self._send(
            tool_call(provider, capability, options, max_age, zero_data_retention)
        )

    async def map(self, url: str, **options: Unpack[t.MapOptions]) -> t.SiteMap:
        """List a site's links."""
        return await self._send(Call("POST", "/v1/map", {**options, "url": url}))

    async def parse(
        self, source: Union[str, bytes, Path], **options: Unpack[t.ParseOptions]
    ) -> t.ParsedFile:
        """Turn a file into markdown. A str is a link, a Path is a file on this computer."""
        return await self._send(await asyncio.to_thread(parse_call, source, options))

    @overload
    async def crawl(
        self,
        url: str,
        *,
        zero_data_retention: Literal[True],
        **options: Unpack[t.PrivateCrawlOptions],
    ) -> t.PrivateCrawl: ...
    @overload
    async def crawl(
        self, url: str, *, wait_timeout: float = 900.0, **options: Unpack[t.CrawlOptions]
    ) -> t.Job: ...
    async def crawl(self, url: str, *, wait_timeout: float = 900.0, **options: Any) -> Any:
        """Read a site's pages, and wait until all are read.

        With zero_data_retention there is no job: the pages come in the same call.
        """
        started = await self._send(Call("POST", CRAWL, {**options, "url": url}))
        if "id" not in started:
            return started
        return await self.wait_crawl(started["id"], wait_timeout=wait_timeout)

    async def start_crawl(self, url: str, **options: Unpack[t.CrawlOptions]) -> t.StartedJob:
        """Start a crawl and return at once with its id."""
        return await self._send(Call("POST", CRAWL, {**options, "url": url}))

    async def get_crawl(self, id: str, *, cursor: Optional[str] = None) -> t.Job:
        """Read a crawl's progress and up to 100 of its pages."""
        return await self._send(page_call(at(CRAWL, id), cursor))

    async def wait_crawl(self, id: str, *, wait_timeout: float = 900.0) -> t.Job:
        """Wait for a crawl that was started, and return it with all its pages."""
        return await self._wait(Wait(CRAWL, id, wait_timeout))

    async def cancel_crawl(self, id: str) -> t.CancelledJob:
        """Stop a crawl. The pages already read stay, and so does their cost."""
        return await self._send(Call("DELETE", at(CRAWL, id)))

    async def batch_scrape(
        self,
        urls: List[str],
        *,
        wait_timeout: float = 900.0,
        **options: Unpack[t.BatchScrapeOptions],
    ) -> t.Job:
        """Read a list of pages, and wait until all are read."""
        started = await self.start_batch_scrape(urls, **options)
        return await self.wait_batch_scrape(started["id"], wait_timeout=wait_timeout)

    async def start_batch_scrape(
        self, urls: List[str], **options: Unpack[t.BatchScrapeOptions]
    ) -> t.StartedJob:
        """Start a batch and return at once with its id."""
        return await self._send(Call("POST", BATCH, {**options, "urls": urls}))

    async def get_batch_scrape(self, id: str, *, cursor: Optional[str] = None) -> t.Job:
        """Read a batch's progress and up to 100 of its pages."""
        return await self._send(page_call(at(BATCH, id), cursor))

    async def wait_batch_scrape(self, id: str, *, wait_timeout: float = 900.0) -> t.Job:
        """Wait for a batch that was started, and return it with all its pages."""
        return await self._wait(Wait(BATCH, id, wait_timeout))

    async def cancel_batch_scrape(self, id: str) -> t.CancelledJob:
        """Stop a batch. The pages already read stay, and so does their cost."""
        return await self._send(Call("DELETE", at(BATCH, id)))

    async def create_browser(self, **options: Unpack[t.BrowserOptions]) -> t.OpenBrowser:
        """Open a browser. It costs money until stop_browser or its timeout."""
        return await self._send(Call("POST", BROWSERS, options))

    async def get_browser(self, id: str) -> t.Browser:
        """Read a browser's status and cost."""
        return await self._send(Call("GET", at(BROWSERS, id)))

    async def list_browsers(self, *, cursor: Optional[str] = None) -> t.BrowserList:
        """List your browsers, newest first."""
        return await self._send(page_call(BROWSERS, cursor))

    async def act(self, id: str, actions: Optional[List[t.BrowserAction]] = None) -> t.BrowserPage:
        """Take steps in a browser, and get the page as text. No steps: just the page."""
        call = Call("POST", f"{at(BROWSERS, id)}/act", {"actions": actions or []}, once=True)
        return await self._send(call)

    async def stop_browser(self, id: str) -> t.Browser:
        """Stop a browser. The answer has what it cost."""
        return await self._send(Call("DELETE", at(BROWSERS, id)))

    async def create_monitor(self, **options: Unpack[t.MonitorOptions]) -> t.Monitor:
        """Watch a page, a tool or a search, and get a webhook when it changes."""
        return await self._send(Call("POST", MONITORS, options))

    async def get_monitor(self, id: str) -> t.Monitor:
        """Read a monitor and its last answer."""
        return await self._send(Call("GET", at(MONITORS, id)))

    async def list_monitors(self, *, cursor: Optional[str] = None) -> t.MonitorList:
        """List your monitors, newest first."""
        return await self._send(page_call(MONITORS, cursor))

    async def update_monitor(self, id: str, **changes: Unpack[t.MonitorChanges]) -> t.Monitor:
        """Change, pause or restart a monitor."""
        return await self._send(Call("PATCH", at(MONITORS, id), changes))

    async def delete_monitor(self, id: str) -> t.DeletedMonitor:
        """Delete a monitor."""
        return await self._send(Call("DELETE", at(MONITORS, id)))

    async def usage(
        self,
        *,
        from_: Optional[str] = None,
        to: Optional[str] = None,
        by: Optional[t.UsageBy] = None,
    ) -> t.Usage:
        """Read your balance and what you spent. Dates look like 2026-01-31."""
        return await self._send(usage_call(from_, to, by))

    async def receipt(self, id: str) -> t.Receipt:
        """Read what one call or job cost, by its request_id or job id."""
        return await self._send(Call("GET", at("/v1/usage", id)))

    async def request(
        self, method: str, path: str, body: Optional[Mapping[str, Any]] = None
    ) -> Any:
        """Call an endpoint that has no method here, with the same key and errors.

        path starts with a slash. A call that is not a GET is never sent again if it may have run.
        """
        return await self._send(raw_call(method, path, body))

    async def close(self) -> None:
        """Close the connections."""
        await self._http.aclose()

    async def __aenter__(self) -> AsyncStophy:
        return self

    async def __aexit__(self, *exc: object) -> None:
        await self.close()

    async def _send(self, call: Call) -> Any:
        for tries in count():
            try:
                return await self._try(call)
            except StophyError as error:
                pause = pause_before_retry(call, error, tries, self._max_retries)
            await asyncio.sleep(pause)

    async def _try(self, call: Call) -> Any:
        ends = call.ends(self._timeout)
        request = built(self._http, call, ends)
        try:
            response = await asyncio.wait_for(self._http.send(request), ends - time.monotonic())
        except (asyncio.TimeoutError, *LOST) as error:
            raise lost(call, error) from error
        return read(call, response, response.content)

    async def _wait(self, wait: Wait) -> Any:
        while True:
            try:
                page = await self._send(wait.call())
            except StophyError as error:
                raise wait.failed(error)
            if wait.finished(page):
                return page
            await asyncio.sleep(wait.pause)
