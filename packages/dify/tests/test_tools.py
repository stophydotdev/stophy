import json
from collections.abc import Iterator
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread
from typing import Any

import pytest
from dify_plugin.errors.tool import ToolProviderCredentialValidationError

from provider.stophy import StophyProvider
from tools.home_search import HomeSearchTool
from tools.job_search import JobSearchTool
from tools.place_search import PlaceSearchTool
from tools.product_search import ProductSearchTool
from tools.read_page import ReadPageTool
from tools.reddit_search import RedditSearchTool
from tools.web_search import WebSearchTool

DATA = {
    "web": [{"url": "https://bun.com", "title": "Bun", "position": 1}],
    "items": [],
}


class FakeStophy:
    def __init__(self) -> None:
        self.requests: list[dict[str, Any]] = []
        self.status = 200
        self.reply: dict[str, Any] = {
            "success": True,
            "data": DATA,
            "cost_usd": 0.001,
            "request_id": "req_1",
        }


@pytest.fixture
def api(monkeypatch: pytest.MonkeyPatch) -> Iterator[FakeStophy]:
    fake = FakeStophy()

    class Handler(BaseHTTPRequestHandler):
        def reply(self, body: Any) -> None:
            fake.requests.append(
                {"path": self.path, "body": body, "auth": self.headers.get("Authorization")}
            )
            payload = json.dumps(fake.reply).encode()
            self.send_response(fake.status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

        def do_POST(self) -> None:
            self.reply(json.loads(self.rfile.read(int(self.headers["Content-Length"]))))

        def do_GET(self) -> None:
            self.reply(None)

        def log_message(self, format: str, *args: Any) -> None:
            pass

    server = HTTPServer(("127.0.0.1", 0), Handler)
    Thread(target=server.serve_forever, daemon=True).start()
    monkeypatch.setenv("STOPHY_BASE_URL", f"http://127.0.0.1:{server.server_port}")
    yield fake
    server.shutdown()


def test_web_search_sends_the_inputs_and_returns_json(api: FakeStophy) -> None:
    tool = WebSearchTool.from_credentials({"api_key": "st_test"})

    messages = list(
        tool.invoke(
            {"query": "bun runtime", "limit": 10.0, "tbs": "", "include_domains": "bun.com, x.com"}
        )
    )

    assert api.requests == [
        {
            "path": "/v1/search",
            "body": {"query": "bun runtime", "limit": 10, "include_domains": ["bun.com", "x.com"]},
            "auth": "Bearer st_test",
        }
    ]
    assert [message.message.json_object for message in messages] == [DATA]


def test_each_site_tool_runs_its_stophy_tool(api: FakeStophy) -> None:
    credentials = {"api_key": "st_test"}

    list(ReadPageTool.from_credentials(credentials).invoke({"url": " https://bun.com/docs "}))
    reddit = list(
        RedditSearchTool.from_credentials(credentials).invoke(
            {"query": "bun runtime", "subreddit": "javascript", "sort": "newest"}
        )
    )
    list(
        PlaceSearchTool.from_credentials(credentials).invoke(
            {"query": "coffee", "location": "Austin, TX", "open_now": False}
        )
    )
    list(
        ProductSearchTool.from_credentials(credentials).invoke(
            {"query": "earbuds", "max_price": 50.0, "sort": "price_low"}
        )
    )
    list(JobSearchTool.from_credentials(credentials).invoke({"query": "nurse", "posted": "week"}))
    list(
        HomeSearchTool.from_credentials(credentials).invoke(
            {"location": "Austin, TX", "min_bedrooms": 3.0, "max_price": 450000.0}
        )
    )

    assert [message.message.json_object for message in reddit] == [DATA]
    assert [request["path"] for request in api.requests] == ["/v1/scrape"] * 6
    assert type(api.requests[-1]["body"]["tool"]["options"]["max_price"]) is int
    assert [request["body"] for request in api.requests] == [
        {"url": "https://bun.com/docs"},
        {
            "tool": {
                "provider": "reddit",
                "capability": "search",
                "options": {"query": "bun runtime", "subreddit": "javascript", "sort": "newest"},
            }
        },
        {
            "tool": {
                "provider": "google_maps",
                "capability": "search",
                "options": {"query": "coffee", "location": "Austin, TX"},
            }
        },
        {
            "tool": {
                "provider": "amazon",
                "capability": "search",
                "options": {"query": "earbuds", "max_price": 50.0, "sort": "price_low"},
            }
        },
        {
            "tool": {
                "provider": "linkedin",
                "capability": "jobs",
                "options": {"query": "nurse", "posted": "week"},
            }
        },
        {
            "tool": {
                "provider": "zillow",
                "capability": "search",
                "options": {"location": "Austin, TX", "min_bedrooms": 3, "max_price": 450000},
            }
        },
    ]


def test_a_long_page_comes_in_parts_that_join_into_the_whole_page(api: FakeStophy) -> None:
    api.reply["data"] = {"markdown": "One two three four"}
    tool = ReadPageTool.from_credentials({"api_key": "st_test"})

    def read(**given: float) -> Any:
        [message] = tool.invoke({"url": "https://example.com", **given})
        return message.message.json_object

    assert read() == {"markdown": "One two three four"}
    assert read(max_chars=9.0) == {"markdown": "One two", "total_chars": 18, "next_start": 7}
    assert read(start=7.0) == {"markdown": " three four", "total_chars": 18}
    assert read(start=99.0) == {"markdown": "", "total_chars": 18}


@pytest.mark.parametrize("limit", [0, "0"])
def test_zero_page_limit_is_refused_before_any_call(api: FakeStophy, limit: int | str) -> None:
    tool = ReadPageTool.from_credentials({"api_key": "st_test"})

    with pytest.raises(ValueError, match="max_chars must be 1 or more"):
        list(tool.invoke({"url": "https://example.com", "max_chars": limit}))

    assert api.requests == []


def test_a_fractional_price_is_refused_before_any_call(api: FakeStophy) -> None:
    tool = HomeSearchTool.from_credentials({"api_key": "st_test"})

    with pytest.raises(ValueError, match="450000.5 is not a whole number"):
        list(tool.invoke({"location": "Austin, TX", "max_price": 450000.5}))

    assert api.requests == []


def test_an_api_error_reaches_dify_with_its_message(api: FakeStophy) -> None:
    api.status = 402
    api.reply = {
        "success": False,
        "error": {"code": "insufficient_balance", "message": "Top up, then retry."},
    }
    tool = WebSearchTool.from_credentials({"api_key": "st_test"})

    with pytest.raises(ValueError, match="Top up, then retry."):
        list(tool.invoke({"query": "bun"}))


def test_a_rejected_key_fails_validation_with_the_api_message(api: FakeStophy) -> None:
    api.status = 401
    api.reply = {
        "success": False,
        "error": {"code": "unauthorized", "message": "That key is not valid."},
    }

    with pytest.raises(ToolProviderCredentialValidationError, match="That key is not valid."):
        StophyProvider().validate_credentials({"api_key": "st_wrong"})

    assert api.requests[0]["path"] == "/v1/usage"
