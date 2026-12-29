from __future__ import annotations

import time
from contextlib import closing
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
    within,
)


class Stophy:
    """The Stophy API. Each method returns the data itself, as a typed dict.

    Options have the API's own names. reply_of(result) gives a call's cost_usd and request_id.
    """

    def __init__(
        self,
        api_key: Optional[str] = None,
        *,
        base_url: Optional[str] = None,
        timeout: float = 250.0,
        max_retries: int = 2,
        transport: Optional[httpx.BaseTransport] = None,
    ) -> None:
        """Reads STOPHY_API_KEY and STOPHY_BASE_URL when they are not given.

        timeout is in seconds, for each try.
        """
        self._http = httpx.Client(**client_settings(api_key, base_url), transport=transport)
        self._timeout = timeout
        self._max_retries = max_retries

    def scrape(self, url: str, **options: Unpack[t.ScrapeOptions]) -> t.Page:
        """Read one page. You get markdown unless you ask for other formats."""
        return self._send(
            Call("POST", "/v1/scrape", {**options, "url": url}, once="actions" in options)
        )

    def search(self, query: str, **options: Unpack[t.SearchOptions]) -> t.SearchResults:
        """Search the web, news, images or site tools.

        With scrape_options each result also has its page, in result["page"].
        """
        once = "actions" in options.get("scrape_options", {})
        return self._send(Call("POST", "/v1/search", {**options, "query": query}, once=once))

    def find_tools(self, words: str) -> List[t.Tool]:
        """Find site tools, like "youtube transcript". Free."""
        return found_tools(self.search(words, sources=["tools"]))

    def tool(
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
        return self._send(tool_call(provider, capability, options, max_age, zero_data_retention))

    def map(self, url: str, **options: Unpack[t.MapOptions]) -> t.SiteMap:
        """List a site's links."""
        return self._send(Call("POST", "/v1/map", {**options, "url": url}))

    def parse(
        self, source: Union[str, bytes, Path], **options: Unpack[t.ParseOptions]
    ) -> t.ParsedFile:
        """Turn a file into markdown. A str is a link, a Path is a file on this computer."""
        return self._send(parse_call(source, options))

    @overload
    def crawl(
        self,
        url: str,
        *,
        zero_data_retention: Literal[True],
        **options: Unpack[t.PrivateCrawlOptions],
    ) -> t.PrivateCrawl: ...
    @overload
    def crawl(
        self, url: str, *, wait_timeout: float = 900.0, **options: Unpack[t.CrawlOptions]
    ) -> t.Job: ...
    def crawl(self, url: str, *, wait_timeout: float = 900.0, **options: Any) -> Any:
        """Read a site's pages, and wait until all are read.

        With zero_data_retention there is no job: the pages come in the same call.
        """
        started = self._send(Call("POST", CRAWL, {**options, "url": url}))
        if "id" not in started:
            return started
        return self.wait_crawl(started["id"], wait_timeout=wait_timeout)

    def start_crawl(self, url: str, **options: Unpack[t.CrawlOptions]) -> t.StartedJob:
        """Start a crawl and return at once with its id."""
        return self._send(Call("POST", CRAWL, {**options, "url": url}))

    def get_crawl(self, id: str, *, cursor: Optional[str] = None) -> t.Job:
        """Read a crawl's progress and up to 100 of its pages."""
        return self._send(page_call(at(CRAWL, id), cursor))

    def wait_crawl(self, id: str, *, wait_timeout: float = 900.0) -> t.Job:
        """Wait for a crawl that was started, and return it with all its pages."""
        return self._wait(Wait(CRAWL, id, wait_timeout))

    def cancel_crawl(self, id: str) -> t.CancelledJob:
        """Stop a crawl. The pages already read stay, and so does their cost."""
        return self._send(Call("DELETE", at(CRAWL, id)))

    def batch_scrape(
        self,
        urls: List[str],
        *,
        wait_timeout: float = 900.0,
        **options: Unpack[t.BatchScrapeOptions],
    ) -> t.Job:
        """Read a list of pages, and wait until all are read."""
        started = self.start_batch_scrape(urls, **options)
        return self.wait_batch_scrape(started["id"], wait_timeout=wait_timeout)

    def start_batch_scrape(
        self, urls: List[str], **options: Unpack[t.BatchScrapeOptions]
    ) -> t.StartedJob:
        """Start a batch and return at once with its id."""
        return self._send(Call("POST", BATCH, {**options, "urls": urls}))

    def get_batch_scrape(self, id: str, *, cursor: Optional[str] = None) -> t.Job:
        """Read a batch's progress and up to 100 of its pages."""
        return self._send(page_call(at(BATCH, id), cursor))

    def wait_batch_scrape(self, id: str, *, wait_timeout: float = 900.0) -> t.Job:
        """Wait for a batch that was started, and return it with all its pages."""
        return self._wait(Wait(BATCH, id, wait_timeout))

    def cancel_batch_scrape(self, id: str) -> t.CancelledJob:
        """Stop a batch. The pages already read stay, and so does their cost."""
        return self._send(Call("DELETE", at(BATCH, id)))

    def create_browser(self, **options: Unpack[t.BrowserOptions]) -> t.OpenBrowser:
        """Open a browser. It costs money until stop_browser or its timeout."""
        return self._send(Call("POST", BROWSERS, options))

    def get_browser(self, id: str) -> t.Browser:
        """Read a browser's status and cost."""
        return self._send(Call("GET", at(BROWSERS, id)))

    def list_browsers(self, *, cursor: Optional[str] = None) -> t.BrowserList:
        """List your browsers, newest first."""
        return self._send(page_call(BROWSERS, cursor))

    def act(self, id: str, actions: Optional[List[t.BrowserAction]] = None) -> t.BrowserPage:
        """Take steps in a browser, and get the page as text. No steps: just the page."""
        call = Call("POST", f"{at(BROWSERS, id)}/act", {"actions": actions or []}, once=True)
        return self._send(call)

    def stop_browser(self, id: str) -> t.Browser:
        """Stop a browser. The answer has what it cost."""
        return self._send(Call("DELETE", at(BROWSERS, id)))

    def create_monitor(self, **options: Unpack[t.MonitorOptions]) -> t.Monitor:
        """Watch a page, a tool or a search, and get a webhook when it changes."""
        return self._send(Call("POST", MONITORS, options))

    def get_monitor(self, id: str) -> t.Monitor:
        """Read a monitor and its last answer."""
        return self._send(Call("GET", at(MONITORS, id)))

    def list_monitors(self, *, cursor: Optional[str] = None) -> t.MonitorList:
        """List your monitors, newest first."""
        return self._send(page_call(MONITORS, cursor))

    def update_monitor(self, id: str, **changes: Unpack[t.MonitorChanges]) -> t.Monitor:
        """Change, pause or restart a monitor."""
        return self._send(Call("PATCH", at(MONITORS, id), changes))

    def delete_monitor(self, id: str) -> t.DeletedMonitor:
        """Delete a monitor."""
        return self._send(Call("DELETE", at(MONITORS, id)))

    def usage(
        self,
        *,
        from_: Optional[str] = None,
        to: Optional[str] = None,
        by: Optional[t.UsageBy] = None,
    ) -> t.Usage:
        """Read your balance and what you spent. Dates look like 2026-01-31."""
        return self._send(usage_call(from_, to, by))

    def receipt(self, id: str) -> t.Receipt:
        """Read what one call or job cost, by its request_id or job id."""
        return self._send(Call("GET", at("/v1/usage", id)))

    def request(self, method: str, path: str, body: Optional[Mapping[str, Any]] = None) -> Any:
        """Call an endpoint that has no method here, with the same key and errors.

        path starts with a slash. A call that is not a GET is never sent again if it may have run.
        """
        return self._send(raw_call(method, path, body))

    def close(self) -> None:
        """Close the connections."""
        self._http.close()

    def __enter__(self) -> Stophy:
        return self

    def __exit__(self, *exc: object) -> None:
        self.close()

    def _send(self, call: Call) -> Any:
        for tries in count():
            try:
                return self._try(call)
            except StophyError as error:
                pause = pause_before_retry(call, error, tries, self._max_retries)
            time.sleep(pause)

    def _try(self, call: Call) -> Any:
        seconds = call.seconds(self._timeout)
        request = built(self._http, call, seconds)
        try:
            with closing(self._http.send(request, stream=True)) as response:
                return read(call, response, within(seconds, response))
        except LOST as error:
            raise lost(call, error) from error

    def _wait(self, wait: Wait) -> Any:
        while True:
            try:
                page = self._send(wait.call())
            except StophyError as error:
                raise wait.failed(error)
            if wait.finished(page):
                return page
            time.sleep(wait.pause)
