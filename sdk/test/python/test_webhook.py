from __future__ import annotations

import time

import pytest

from stophy import StophyError, read_webhook

SECRET = "whsec_test"
SIGNED_AT = 1_800_000_000
BODY = r"""{"event_id":"evt_1","type":"job.page","id":"crawl_1","kind":"crawl","data":[{"index":0,"markdown":"Caf\u00e9 é"}],"metadata":null}"""
DIGEST = "4fa56102b4e395892cdaba7d7267e6ed724e8e24b393191849e52284ba55b6a0"
SIGNATURE = f"t={SIGNED_AT},v1={DIGEST}"


@pytest.fixture(autouse=True)
def now(monkeypatch: pytest.MonkeyPatch):
    def at(seconds: int) -> None:
        monkeypatch.setattr(time, "time", lambda: seconds)

    at(SIGNED_AT)
    return at


@pytest.mark.parametrize("body", [BODY, BODY.encode()])
@pytest.mark.parametrize(
    "signature", [SIGNATURE, f"t={SIGNED_AT},v1={'0' * 64},v1={DIGEST}"]
)
def test_a_webhook_signed_by_stophy_gives_its_event(body, signature) -> None:
    event = read_webhook(body, signature, SECRET)
    assert event["type"] == "job.page"
    assert event["data"] == [{"index": 0, "markdown": "Café é"}]


@pytest.mark.parametrize(
    ("body", "signature", "secret"),
    [
        (BODY, None, SECRET),
        (BODY, "v1=é", SECRET),
        (BODY, f"t={SIGNED_AT}", SECRET),
        (BODY, f"{SIGNATURE}0", SECRET),
        (BODY, f"{SIGNATURE}=x", SECRET),
        (BODY, f"t={SIGNED_AT + 1},v1={DIGEST}", SECRET),
        (BODY + " ", SIGNATURE, SECRET),
        (BODY, SIGNATURE, "whsec_other"),
    ],
)
def test_anything_else_is_refused(body, signature, secret) -> None:
    with pytest.raises(StophyError) as caught:
        read_webhook(body, signature, secret)
    assert caught.value.code == "invalid_signature"


def test_a_webhook_the_live_api_sent_is_read(now) -> None:
    now(1_798_519_413)
    body = (
        '{"data":[],"event_id":"evt_34b114ea1ac548df926d0f4a84b56cfc","id":"crawl__3fwWXuwU835ntUd",'
        '"kind":"crawl","metadata":null,"type":"job.started"}'
    )
    signature = "t=1798519413,v1=69b7bd40ed9b52bcc3823326ccd68fdd988b4ce892c6e1486ae8ebedb6fbe55b"
    event = read_webhook(body, signature, SECRET)
    assert event["type"] == "job.started"
    assert event["id"] == "crawl__3fwWXuwU835ntUd"


def test_a_missing_secret_is_never_accepted() -> None:
    with pytest.raises(ValueError):
        read_webhook(BODY, SIGNATURE, "")


def test_an_old_webhook_is_refused(now) -> None:
    now(SIGNED_AT + 300)
    assert read_webhook(BODY, SIGNATURE, SECRET)["event_id"] == "evt_1"
    now(SIGNED_AT + 301)
    with pytest.raises(StophyError, match="more than 5 minutes ago"):
        read_webhook(BODY, SIGNATURE, SECRET)
