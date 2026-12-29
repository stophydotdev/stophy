from __future__ import annotations

import json
import math
import os
import random
import time
from dataclasses import dataclass, field
from importlib.metadata import version
from pathlib import Path
from typing import Any, Dict, List, Mapping, Optional, Union, cast
from urllib.parse import quote

import httpx

from .errors import StophyError
from .types import Job, JobItem, Reply

MAX_RETRY_WAIT_SECONDS = 60
MAY_HAVE_RUN = "It may have run and been charged. Check your usage before you send it again."
UNSENT = (httpx.ConnectError, httpx.ConnectTimeout, httpx.PoolTimeout)
LOST = (httpx.TransportError, httpx.DecodingError)

CRAWL = "/v1/crawl"
BATCH = "/v1/batch/scrape"
BROWSERS = "/v1/browsers"
MONITORS = "/v1/monitor"


class Fields(Dict[str, Any]):
    reply: Reply


class Rows(List[Any]):
    reply: Reply


def reply_of(result: Any) -> Reply:
    """The rest of the reply that brought this result: request_id, cost_usd and warnings.

    Give it the object a Stophy method returned, not a copy or a part of it.
    """
    if isinstance(result, (Fields, Rows)):
        return result.reply
    raise TypeError("reply_of takes an object a Stophy method returned.")


@dataclass
class Call:
    method: str
    path: str
    body: Optional[Mapping[str, Any]] = None
    query: Dict[str, str] = field(default_factory=lambda: {})
    file: Optional[tuple[str, bytes]] = None
    acts: bool = False

    def sent_with(self) -> Dict[str, Any]:
        if self.file is not None:
            return {"files": {"file": self.file}, "data": {"options": json.dumps(self.body)}}
        if self.body is not None:
            return {"json": self.body}
        return {"params": self.query}

    def warned(self, message: str) -> str:
        return f"{message} {MAY_HAVE_RUN}" if self.method == "POST" else message

    def can_repeat(self, error: StophyError) -> bool:
        if error.code in ("rate_limited", "connection_failed"):
            return True
        if self.method == "POST":
            return error.code == "upstream_unavailable" and not self.acts
        return error.status == 0 or error.status >= 500


def client_settings(api_key: Optional[str], base_url: Optional[str], timeout: float) -> Any:
    key = (api_key or os.getenv("STOPHY_API_KEY") or "").strip()
    return {
        "base_url": base_url or os.getenv("STOPHY_BASE_URL") or "https://api.stophy.dev",
        "headers": {
            "Authorization": f"Bearer {key}".strip(),
            "User-Agent": f"stophy-python/{version('stophy')}",
        },
        "timeout": httpx.Timeout(timeout, connect=10.0),
    }


def at(path: str, id: str) -> str:
    return f"{path}/{quote(id, safe='')}"


def tool_call(
    provider: str,
    capability: str,
    options: Mapping[str, Any],
    max_age: Optional[int],
    zero_data_retention: bool,
) -> Call:
    body: Dict[str, Any] = {
        "tool": {"provider": provider, "capability": capability, "options": options}
    }
    if max_age is not None:
        body["max_age"] = max_age
    if zero_data_retention:
        body["zero_data_retention"] = True
    return Call("POST", "/v1/scrape", body)


def parse_call(source: Union[str, bytes, Path], options: Mapping[str, Any]) -> Call:
    if isinstance(source, str):
        return Call("POST", "/v1/parse", {**options, "url": source})
    file = ("file", source) if isinstance(source, bytes) else (source.name, source.read_bytes())
    return Call("POST", "/v1/parse", options, file=file)


def usage_call(from_: Optional[str], to: Optional[str], by: Optional[str]) -> Call:
    asked = {"from": from_, "to": to, "by": by}
    query = {name: value for name, value in asked.items() if value is not None}
    return Call("GET", "/v1/usage", query=query)


def page_call(path: str, cursor: Optional[str]) -> Call:
    return Call("GET", path, query={} if cursor is None else {"cursor": cursor})


def found_tools(found: Any) -> Any:
    tools = Rows(found.get("tools", []))
    tools.reply = found.reply
    return tools


def read(call: Call, response: httpx.Response) -> Any:
    status = response.status_code
    try:
        answer = response.json()
    except ValueError:
        answer = None
    fields = cast(Dict[str, Any], answer) if isinstance(answer, dict) else {}
    request_id = fields.get("request_id") or response.headers.get("x-request-id")
    error = fields.get("error")
    if error:
        raise StophyError(
            error["message"],
            code=error["code"],
            status=status,
            request_id=request_id,
            param=error.get("param"),
            retry_after=_retry_after(response),
        )
    if not response.is_success or not fields:
        message = f"Stophy sent an answer we could not read, with status {status}."
        raise StophyError(
            call.warned(message), code="no_reply", status=status, request_id=request_id
        )
    data = Fields(fields["data"] if fields.get("success") is True else fields)
    data.reply = {"warnings": fields.get("warnings", [])}
    if request_id is not None:
        data.reply["request_id"] = request_id
    if "cost_usd" in fields:
        data.reply["cost_usd"] = fields["cost_usd"]
    return data


def _retry_after(response: httpx.Response) -> Optional[float]:
    try:
        seconds = float(response.headers.get("retry-after", ""))
    except ValueError:
        return None
    return seconds if math.isfinite(seconds) and seconds >= 0 else None


def lost(call: Call, error: httpx.HTTPError) -> StophyError:
    reason = str(error) or type(error).__name__
    if isinstance(error, UNSENT):
        return StophyError(f"Could not reach Stophy: {reason}", code="connection_failed", status=0)
    return StophyError(call.warned(f"No answer from Stophy: {reason}."), code="no_reply", status=0)


def pause_before_retry(call: Call, error: StophyError, tries: int, max_retries: int) -> float:
    backoff = 2**tries * (0.25 + random.random() / 4)
    seconds = backoff if error.retry_after is None else error.retry_after
    if tries >= max_retries or seconds > MAX_RETRY_WAIT_SECONDS or not call.can_repeat(error):
        raise error
    return seconds


class Wait:
    def __init__(self, path: str, id: str, timeout: float) -> None:
        self.path = path
        self.id = id
        self.timeout = timeout
        self.deadline = time.monotonic() + timeout
        self.items: List[JobItem] = []
        self.cursor: Optional[str] = None
        self.pause = 0.0

    def call(self) -> Call:
        return page_call(at(self.path, self.id), self.cursor)

    def failed(self, error: StophyError) -> StophyError:
        error.job_id = self.id
        return error

    def finished(self, page: Job) -> bool:
        self.items.extend(page["items"])
        self.cursor = page.get("next_cursor", self.cursor)
        if page["status"] not in ("queued", "running"):
            self.pause = 0.0
            page["items"] = self.items
            return "next_cursor" not in page
        self.pause = min(self.pause + 1.0, 5.0)
        if time.monotonic() + self.pause > self.deadline:
            raise StophyError(
                f"{self.id} is still running after {self.timeout:g} seconds. "
                "Wait for it again with its id, or cancel it.",
                code="wait_timeout",
                status=0,
                job_id=self.id,
            )
        return False
