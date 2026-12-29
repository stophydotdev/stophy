import json
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from queue import Queue
from socket import socket
from threading import Barrier, Thread
from typing import Any, Iterator

import pytest
from langchain_core.messages import ToolMessage
from pydantic import SecretStr

from langchain_stophy import (
    StophyHomeSearch,
    StophyJobSearch,
    StophyPlaceSearch,
    StophyProductSearch,
    StophyReadPage,
    StophyRedditSearch,
    StophyToolkit,
    StophyWebSearch,
)

DATA = {
    "web": [{"url": "https://bun.com", "title": "Bun", "position": 1}],
    "items": [],
}


class FakeStophy:
    def __init__(self) -> None:
        self.requests: list[dict[str, Any]] = []
        self.connections: list[int] = []
        self.closed: Queue[int] = Queue()
        self.parallel: Barrier | None = None
        self.status = 200
        self.reply: dict[str, Any] = {
            "success": True,
            "data": DATA,
            "cost_usd": 0.001,
            "request_id": "req_1",
        }


@contextmanager
def loopback_stophy() -> Iterator[tuple[FakeStophy, str]]:
    fake = FakeStophy()

    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def do_POST(self) -> None:
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            fake.requests.append(
                {"path": self.path, "body": body, "auth": self.headers.get("Authorization")}
            )
            if fake.parallel is not None:
                fake.parallel.wait()
            payload = json.dumps(fake.reply).encode()
            self.send_response(fake.status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

        def finish(self) -> None:
            super().finish()
            fake.closed.put(self.client_address[1])

        def log_message(self, format: str, *args: Any) -> None:
            pass

    class CountingServer(ThreadingHTTPServer):
        def get_request(self) -> tuple[socket, tuple[str, int]]:
            connection, peer = super().get_request()
            fake.connections.append(peer[1])
            return connection, peer

    with CountingServer(("127.0.0.1", 0), Handler) as server:
        thread = Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            yield fake, f"http://127.0.0.1:{server.server_port}"
        finally:
            server.shutdown()
            thread.join()


@pytest.fixture
def api(monkeypatch: pytest.MonkeyPatch) -> Iterator[FakeStophy]:
    with loopback_stophy() as (fake, url):
        monkeypatch.setenv("STOPHY_BASE_URL", url)
        yield fake


def test_a_long_page_comes_in_parts_that_join_into_the_whole_page(api: FakeStophy) -> None:
    api.reply["data"] = {"markdown": "One two three four"}
    tool = StophyReadPage(api_key=SecretStr("st_test"))
    url = "https://example.com"

    assert tool.invoke({"url": url}) == {"markdown": "One two three four"}
    first = tool.invoke({"url": url, "max_chars": 9})
    assert first == {"markdown": "One two", "total_chars": 18, "next_start": 7}
    last = tool.invoke({"url": url, "start": 7})
    assert last == {"markdown": " three four", "total_chars": 18}
    assert tool.invoke({"url": url, "start": 99}) == {"markdown": "", "total_chars": 18}


def test_toolkit_reuses_one_connection_across_tools(api: FakeStophy) -> None:
    toolkit = StophyToolkit(api_key=SecretStr("st_toolkit"))
    tools = {tool.name: tool for tool in toolkit.get_tools()}
    assert tools["stophy_web_search"].invoke({"query": "first"}) == DATA
    assert tools["stophy_read_page"].invoke({"url": "https://example.com"}) == DATA
    copy = toolkit.get_tools()[0].model_copy(deep=True)
    assert copy.invoke({"query": "second"}) == DATA
    assert len(api.connections) == 1
    toolkit.close()
    assert api.closed.get(timeout=3) == api.connections[0]
    with pytest.raises(RuntimeError, match="closed"):
        copy.invoke({"query": "after close"})


def test_parallel_calls_close_both_sockets_without_affecting_another_toolkit(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    with loopback_stophy() as (first, first_url), loopback_stophy() as (second, second_url):
        monkeypatch.setenv("STOPHY_BASE_URL", second_url)
        with StophyToolkit(api_key=SecretStr("st_second")) as other:
            other_search = other.get_tools()[0]
            monkeypatch.setenv("STOPHY_BASE_URL", first_url)
            with StophyToolkit(api_key=SecretStr("st_first")) as toolkit:
                search = toolkit.get_tools()[0]
                first.parallel = Barrier(2, timeout=3)
                with ThreadPoolExecutor(max_workers=2) as pool:
                    replies = list(pool.map(search.invoke, [{"query": "a"}, {"query": "b"}]))
                assert replies == [DATA, DATA]
                assert len(first.connections) == 2
            closed = {first.closed.get(timeout=3), first.closed.get(timeout=3)}
            assert closed == set(first.connections)
            assert other_search.invoke({"query": "c"}) == DATA
            assert [request["auth"] for request in first.requests] == ["Bearer st_first"] * 2
            assert [request["auth"] for request in second.requests] == ["Bearer st_second"]
        assert second.closed.get(timeout=3) == second.connections[0]


def test_sends_the_input_and_gives_the_model_json(api: FakeStophy) -> None:
    tool = StophyWebSearch(api_key=SecretStr("st_test"))

    message = tool.invoke(
        {
            "name": tool.name,
            "args": {"query": "bun runtime", "include_domains": ["bun.com"]},
            "id": "1",
            "type": "tool_call",
        }
    )

    assert api.requests == [
        {
            "path": "/v1/search",
            "body": {"query": "bun runtime", "include_domains": ["bun.com"]},
            "auth": "Bearer st_test",
        }
    ]
    assert isinstance(message, ToolMessage)
    assert json.loads(str(message.content)) == DATA


def test_an_api_error_reaches_the_model_as_an_error_message(api: FakeStophy) -> None:
    api.status = 401
    api.reply = {
        "success": False,
        "error": {"code": "unauthorized", "message": "Missing or invalid API key."},
    }
    tool = StophyHomeSearch()

    message = tool.invoke(
        {"name": tool.name, "args": {"location": "Austin, TX"}, "id": "1", "type": "tool_call"}
    )

    assert isinstance(message, ToolMessage)
    assert message.status == "error"
    assert message.content == "Missing or invalid API key."


def test_site_tools_run_their_stophy_tool(api: FakeStophy) -> None:
    key = SecretStr("st_test")
    reddit = {"query": "bun", "subreddit": "javascript", "sort": "newest", "time": "week"}
    place = {"query": "coffee", "location": "Austin, TX"}
    product = {"query": "earbuds", "max_price": 50, "sort": "price_low"}
    job = {"query": "data analyst", "posted": "week"}
    home = {"location": "Austin, TX", "min_bedrooms": 3, "max_price": 450000}

    assert StophyRedditSearch(api_key=key).invoke(reddit) == DATA
    StophyPlaceSearch(api_key=key).invoke(place)
    StophyProductSearch(api_key=key).invoke(product)
    StophyJobSearch(api_key=key).invoke(job)
    StophyHomeSearch(api_key=key).invoke({**home, "max_price": 450000.0})

    assert {request["path"] for request in api.requests} == {"/v1/scrape"}
    assert type(api.requests[-1]["body"]["tool"]["options"]["max_price"]) is int
    assert [request["body"]["tool"] for request in api.requests] == [
        {"provider": "reddit", "capability": "search", "options": reddit},
        {"provider": "google_maps", "capability": "search", "options": place},
        {"provider": "amazon", "capability": "search", "options": product},
        {"provider": "linkedin", "capability": "jobs", "options": job},
        {"provider": "zillow", "capability": "search", "options": home},
    ]
