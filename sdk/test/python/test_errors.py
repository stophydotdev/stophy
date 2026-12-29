from __future__ import annotations

import asyncio
from typing import Any

import pytest
from conftest import FakeApi, Serve, failure, ok

from stophy import AsyncStophy, Stophy, StophyError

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
    assert len(api.received) == 2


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


def test_a_private_crawl_answers_in_the_same_call(serve: Serve, ask) -> None:
    api = serve(
        ok({"status": "partial", "items": [], "failed": [], "remaining": ["x"]})
    )
    crawl = ask(api, "crawl", "https://a.com", zero_data_retention=True)
    assert crawl["remaining"] == ["x"]
    assert len(api.received) == 1
