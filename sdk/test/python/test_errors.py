from __future__ import annotations

import asyncio
import json
import threading
import time
from typing import Any

import httpx
import pytest
from conftest import FakeApi, Serve, failure, ok

from stophy import AsyncStophy, Stophy, StophyError
from stophy.transport import Wait

ENTER = [{"type": "press", "key": "Enter"}]


@pytest.fixture(params=["sync", "async"])
def ask(request):
    def run(
        api: FakeApi, name: str, *args: Any, client: Any = None, **options: Any
    ) -> Any:
        settings = {"base_url": api.base_url, **(client or {})}
        if request.param == "sync":
            with Stophy("st_test", **settings) as stophy:
                return getattr(stophy, name)(*args, **options)

        async def call() -> Any:
            async with AsyncStophy("st_test", **settings) as stophy:
                return await getattr(stophy, name)(*args, **options)

        return asyncio.run(call())

    return run


def test_an_error_carries_what_the_api_said(serve: Serve, ask) -> None:
    api = serve(failure(429, "rate_limited", retry_after="61", param="limit"))
    with pytest.raises(StophyError) as caught:
        ask(api, "search", "bun")
    assert vars(caught.value) == {
        "message": "It was rate_limited.",
        "code": "rate_limited",
        "status": 429,
        "request_id": "req_bad",
        "param": "limit",
        "retry_after": 61,
        "job_id": None,
    }
    assert len(api.received) == 1


def test_a_call_the_api_refused_for_free_is_sent_again(serve: Serve, ask) -> None:
    api = serve(
        failure(429, "rate_limited", retry_after="0"),
        failure(502, "upstream_unavailable", retry_after="0"),
        ok({"markdown": "ok"}),
    )
    assert ask(api, "scrape", "https://a.com") == {"markdown": "ok"}
    assert len(api.received) == 3


@pytest.mark.parametrize(
    ("answer", "code", "status"),
    [
        ("drop", "no_reply", 0),
        ("hang", "no_reply", 0),
        ({"status": 502, "body": b"<html>"}, "no_reply", 502),
        ({"status": 200, "body": b"{"}, "no_reply", 200),
        (failure(503, "charge_unresolved", retry_after="0"), "charge_unresolved", 503),
    ],
)
def test_a_paid_call_that_may_have_run_is_never_sent_again(
    serve: Serve, ask, answer, code, status
) -> None:
    api = serve(answer)
    with pytest.raises(StophyError) as caught:
        ask(api, "scrape", "https://a.com", client={"timeout": 0.2})
    assert (caught.value.code, caught.value.status) == (code, status)
    assert ("may have run and been charged" in str(caught.value)) == (
        code == "no_reply"
    )
    assert len(api.received) == 1


def test_steps_that_may_have_run_are_not_run_twice(serve: Serve, ask) -> None:
    api = serve(failure(502, "upstream_unavailable", retry_after="0"))
    with pytest.raises(StophyError):
        ask(api, "act", "br", ENTER)
    with pytest.raises(StophyError):
        ask(api, "scrape", "https://a.com", actions=ENTER)
    with pytest.raises(StophyError):
        ask(api, "request", "POST", "/v1/browsers/br/act", {"actions": ENTER})
    assert len(api.received) == 3


def test_request_sends_a_write_once_however_its_method_is_spelled(
    serve: Serve, ask
) -> None:
    api = serve(failure(503, "charge_unresolved", retry_after="0"))
    for method, path in (("post", "/v1/scrape"), ("DELETE", "/v1/profiles/p")):
        with pytest.raises(StophyError):
            ask(api, "request", method, path)
    assert api.calls() == ["POST /v1/scrape", "DELETE /v1/profiles/p"]


@pytest.mark.parametrize(
    "path", [".evil.test/x", "https://evil.test/x", "//evil.test/x", "@evil.test/x", ""]
)
def test_request_never_sends_the_key_to_another_host(serve: Serve, ask, path) -> None:
    api = serve(ok({}))
    with pytest.raises(ValueError):
        ask(api, "request", "GET", path, client={"max_retries": 0})
    assert api.received == []


def test_request_keeps_the_query_in_its_path(serve: Serve, ask) -> None:
    api = serve(ok({"items": []}))
    ask(api, "request", "GET", "/v1/profiles?cursor=42")
    assert api.calls() == ["GET /v1/profiles?cursor=42"]


@pytest.mark.parametrize("client", [Stophy, AsyncStophy])
def test_a_key_with_a_character_no_key_has_is_refused_and_never_shown(client) -> None:
    with pytest.raises(StophyError) as caught:
        client("st_secret\nvalue")
    assert "secret" not in str(caught.value)
    client(" st_test\n")


def test_async_parse_reads_the_file_away_from_the_event_loop(
    serve: Serve, tmp_path
) -> None:
    api = serve(ok({"markdown": "Hi"}))
    readers: list[threading.Thread] = []

    class Watched(type(tmp_path)):
        def read_bytes(self) -> bytes:
            readers.append(threading.current_thread())
            return b"a,b"

    async def run() -> None:
        async with AsyncStophy("st_test", base_url=api.base_url) as stophy:
            await stophy.parse(Watched(tmp_path / "table.csv"))

    asyncio.run(run())
    assert readers and readers[0] is not threading.main_thread()


def test_a_free_read_is_sent_again_after_a_lost_reply(serve: Serve, ask) -> None:
    api = serve("drop", ok({"id": "c"}))
    assert ask(api, "get_crawl", "c") == {"id": "c"}
    assert len(api.received) == 2


def test_a_server_that_cannot_be_reached_is_the_same_class_of_error(
    serve: Serve, ask
) -> None:
    with pytest.raises(StophyError) as caught:
        ask(
            serve(),
            "search",
            "a",
            client={"base_url": "http://127.0.0.1:1", "max_retries": 0},
        )
    assert caught.value.code == "connection_failed"


def item(index: int) -> dict[str, Any]:
    return {"index": index, "url": f"https://a.com/{index}", "markdown": str(index)}


def job(status: str, *items: Any, **more: Any) -> dict[str, Any]:
    return ok({"id": "crawl_1", "status": status, "items": list(items), **more})


STARTED = ok({"id": "crawl_1", "status": "queued"})


def test_crawl_waits_and_returns_one_job_with_every_page(serve: Serve, ask) -> None:
    api = serve(
        STARTED,
        job("running", item(0), next_cursor="0"),
        job("completed", item(1), next_cursor="1"),
        job("completed", item(2), total_cost_usd=0.003),
    )
    done = ask(api, "crawl", "https://a.com", limit=3)
    assert done == {
        "id": "crawl_1",
        "status": "completed",
        "items": [item(0), item(1), item(2)],
        "total_cost_usd": 0.003,
    }
    assert api.calls() == [
        "POST /v1/crawl",
        "GET /v1/crawl/crawl_1",
        "GET /v1/crawl/crawl_1?cursor=0",
        "GET /v1/crawl/crawl_1?cursor=1",
    ]


def test_a_batch_that_fails_keeps_the_pages_it_read(serve: Serve, ask) -> None:
    api = serve(
        STARTED, job("failed", item(0), error={"code": "internal", "message": "x"})
    )
    done = ask(api, "batch_scrape", ["https://a.com/0"])
    assert (done["status"], done["items"]) == ("failed", [item(0)])


@pytest.mark.parametrize(
    ("answer", "code"),
    [
        (job("running", next_cursor="-1"), "wait_timeout"),
        (failure(401, "unauthorized"), "unauthorized"),
    ],
)
def test_a_wait_that_fails_keeps_the_jobs_id(serve: Serve, ask, answer, code) -> None:
    with pytest.raises(StophyError) as caught:
        ask(serve(STARTED, answer), "crawl", "https://a.com", wait_timeout=0.1)
    assert (caught.value.code, caught.value.job_id) == (code, "crawl_1")


@pytest.mark.parametrize(
    "answer",
    [
        "hang",
        "trickle",
        failure(429, "rate_limited", retry_after="30"),
        job("completed", next_cursor="0"),
    ],
)
def test_a_wait_ends_on_time_whatever_the_api_does(serve: Serve, ask, answer) -> None:
    started = time.monotonic()
    with pytest.raises(StophyError) as caught:
        ask(serve(answer), "wait_crawl", "crawl_1", wait_timeout=0.3)
    assert (caught.value.code, caught.value.job_id) == ("wait_timeout", "crawl_1")
    assert time.monotonic() - started < 2


def test_a_sync_wait_keeps_one_deadline_from_start_to_success(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    clock = [0.0]
    monkeypatch.setattr(time, "monotonic", lambda: clock[0])
    body = json.dumps(job("completed")["body"]).encode()

    def wait_for(seconds_to_headers: float, chunks: list[bytes]) -> float:
        def stream():
            for chunk in chunks:
                clock[0] += 0.5
                yield chunk

        def answer(_request: httpx.Request) -> httpx.Response:
            clock[0] += seconds_to_headers
            return httpx.Response(200, content=stream())

        clock[0] = 0.0
        stophy = Stophy(
            "st_test", base_url="http://test", transport=httpx.MockTransport(answer)
        )
        with pytest.raises(StophyError) as caught:
            stophy.wait_crawl("crawl_1", wait_timeout=5)
        assert (caught.value.code, caught.value.job_id) == ("wait_timeout", "crawl_1")
        return clock[0]

    assert wait_for(10, [body]) == 10.5
    assert wait_for(4, [b" "] * 20 + [body]) <= 6


def test_a_success_after_the_deadline_is_not_a_success(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    clock = [0.0]
    monkeypatch.setattr(time, "monotonic", lambda: clock[0])
    wait = Wait("/v1/crawl", "crawl_1", 5)
    clock[0] = 6.0
    with pytest.raises(StophyError, match="ran out"):
        wait.finished({"id": "crawl_1", "status": "completed", "items": []})


def test_a_private_crawl_answers_in_the_same_call(serve: Serve, ask) -> None:
    api = serve(
        ok({"status": "partial", "items": [], "failed": [], "remaining": ["x"]})
    )
    crawl = ask(api, "crawl", "https://a.com", zero_data_retention=True)
    assert crawl["remaining"] == ["x"]
    assert len(api.received) == 1
