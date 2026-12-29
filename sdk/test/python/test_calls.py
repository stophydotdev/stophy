from __future__ import annotations

import asyncio
import inspect
import re
from pathlib import Path

import pytest
from conftest import Serve, ok

from stophy import AsyncStophy, Stophy, reply_of

ROOT = Path(__file__).parents[2]
URL = "https://a.com"
MONITOR = {"run": {"url": URL}, "every": "1d", "webhook": {"url": "https://b.com"}}
TOOL = {"provider": "youtube", "capability": "transcript", "options": {"video": "x"}}
CASES = [
    (
        "scrape",
        (URL,),
        {"mobile": True},
        "POST /v1/scrape",
        {"url": URL, "mobile": True},
    ),
    ("search", ("bun",), {"limit": 3}, "POST /v1/search", {"query": "bun", "limit": 3}),
    (
        "tool",
        ("youtube", "transcript"),
        {"video": "x", "max_age": 0},
        "POST /v1/scrape",
        {"tool": TOOL, "max_age": 0},
    ),
    ("map", (URL,), {"search": "docs"}, "POST /v1/map", {"url": URL, "search": "docs"}),
    ("parse", (URL,), {"pages": "1-2"}, "POST /v1/parse", {"url": URL, "pages": "1-2"}),
    ("start_crawl", (URL,), {"limit": 2}, "POST /v1/crawl", {"url": URL, "limit": 2}),
    ("get_crawl", ("c/1",), {"cursor": "9"}, "GET /v1/crawl/c%2F1?cursor=9", None),
    ("cancel_crawl", ("c",), {}, "DELETE /v1/crawl/c", None),
    ("start_batch_scrape", ([URL],), {}, "POST /v1/batch/scrape", {"urls": [URL]}),
    ("get_batch_scrape", ("b",), {}, "GET /v1/batch/scrape/b", None),
    ("cancel_batch_scrape", ("b",), {}, "DELETE /v1/batch/scrape/b", None),
    ("create_browser", (), {}, "POST /v1/browsers", {}),
    ("get_browser", ("br",), {}, "GET /v1/browsers/br", None),
    ("list_browsers", (), {}, "GET /v1/browsers", None),
    (
        "act",
        ("br", [{"type": "back"}]),
        {},
        "POST /v1/browsers/br/act",
        {"actions": [{"type": "back"}]},
    ),
    ("stop_browser", ("br",), {}, "DELETE /v1/browsers/br", None),
    ("create_monitor", (), MONITOR, "POST /v1/monitor", MONITOR),
    ("get_monitor", ("m",), {}, "GET /v1/monitor/m", None),
    ("list_monitors", (), {"cursor": "2"}, "GET /v1/monitor?cursor=2", None),
    ("update_monitor", ("m",), {"alert": None}, "PATCH /v1/monitor/m", {"alert": None}),
    ("delete_monitor", ("m",), {}, "DELETE /v1/monitor/m", None),
    ("usage", (), {"from_": "2026-01-01"}, "GET /v1/usage?from=2026-01-01", None),
    ("receipt", ("req_1",), {}, "GET /v1/usage/req_1", None),
    (
        "request",
        ("POST", "/v1/profiles", {"name": "a"}),
        {},
        "POST /v1/profiles",
        {"name": "a"},
    ),
]


@pytest.mark.parametrize(("name", "args", "options", "call", "body"), CASES)
def test_each_method_sends_the_apis_own_path_and_names(
    serve: Serve, name, args, options, call, body
) -> None:
    api = serve(ok({"ok": 1}))

    async def run() -> None:
        async with AsyncStophy("st_test", base_url=api.base_url) as stophy:
            assert await getattr(stophy, name)(*args, **options) == {"ok": 1}

    with Stophy("st_test", base_url=api.base_url) as stophy:
        assert getattr(stophy, name)(*args, **options) == {"ok": 1}
    asyncio.run(run())
    assert api.calls() == [call, call]
    assert [api.body(0), api.body(1)] == [body, body]


def test_both_clients_and_the_typescript_client_have_the_same_methods() -> None:
    def methods(owner: type) -> dict[str, str]:
        found = inspect.getmembers(owner, inspect.isfunction)
        return {
            name: str(inspect.signature(f))
            for name, f in found
            if not name.startswith("_")
        }

    assert methods(Stophy) == methods(AsyncStophy)
    source = (ROOT / "packages/typescript/src/client.ts").read_text()
    names = set(re.findall(r"^  (?:async )?([a-z]\w+)[<(]", source, re.M)) - {
        "constructor"
    }
    snake = {
        re.sub(r"([A-Z])", lambda found: f"_{found[1].lower()}", name) for name in names
    }
    assert snake == set(methods(Stophy)) - {"close"}


def test_a_method_returns_the_data_and_reply_of_gives_the_rest(serve: Serve) -> None:
    api = serve(
        ok(
            {"markdown": "# Hi"},
            cost_usd=0.001,
            warnings=[{"code": "a", "message": "b"}],
        )
    )
    page = Stophy("st_test", base_url=api.base_url).scrape(URL)
    assert page == {"markdown": "# Hi"}
    assert reply_of(page) == {
        "request_id": "req_1",
        "cost_usd": 0.001,
        "warnings": [{"code": "a", "message": "b"}],
    }
    with pytest.raises(TypeError):
        reply_of(dict(page))
    headers = api.received[0]["headers"]
    assert headers["authorization"] == "Bearer st_test"
    assert headers["user-agent"].startswith("stophy-python/")


def test_find_tools_returns_the_list_and_usage_has_no_envelope(serve: Serve) -> None:
    api = serve(
        ok({"tools": [{"provider": "reddit"}]}),
        {"body": {"balance_usd": 2, "usage": []}, "headers": {"x-request-id": "req_2"}},
    )
    stophy = Stophy("st_test", base_url=api.base_url)
    tools = stophy.find_tools("reddit")
    assert tools == [{"provider": "reddit"}]
    assert reply_of(tools)["request_id"] == "req_1"
    assert api.body() == {"query": "reddit", "sources": ["tools"]}
    usage = stophy.usage()
    assert usage["balance_usd"] == 2
    assert reply_of(usage)["request_id"] == "req_2"


def test_parse_uploads_a_file_with_its_name_and_options(serve: Serve, tmp_path) -> None:
    api = serve(ok({"markdown": "Hi"}))
    file = tmp_path / "table.csv"
    file.write_text("a,b")
    Stophy("st_test", base_url=api.base_url).parse(file, ocr="off")
    request = api.received[0]
    assert request["headers"]["content-type"].startswith(
        "multipart/form-data; boundary="
    )
    assert b'name="file"; filename="table.csv"' in request["body"]
    assert b'{"ocr": "off"}' in request["body"]
