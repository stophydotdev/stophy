from __future__ import annotations

import json
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any, Callable, Dict, List, Optional

import pytest


class FakeApi:
    def __init__(self, answers: List[Any]) -> None:
        self.received: List[Dict[str, Any]] = []
        self.sent: List[int] = []
        self.stopped = threading.Event()
        outer = self

        class Handler(BaseHTTPRequestHandler):
            def answer(self) -> None:
                body = self.rfile.read(int(self.headers.get("content-length", 0)))
                outer.received.append(
                    {
                        "call": f"{self.command} {self.path}",
                        "body": body,
                        "headers": self.headers,
                    }
                )
                answer = answers[min(len(outer.received), len(answers)) - 1]
                if answer == "hang":
                    outer.stopped.wait()
                if answer in ("hang", "drop"):
                    self.connection.close()
                    return
                if answer == "trickle":
                    self.send_response(200)
                    self.send_header("content-length", "100")
                    self.end_headers()
                    while not outer.stopped.wait(0.05) and len(outer.sent) < 100:
                        outer.sent.append(self.wfile.write(b" "))
                    return
                body = answer["body"]
                data = body if isinstance(body, bytes) else json.dumps(body).encode()
                self.send_response(answer.get("status", 200))
                for name, value in answer.get("headers", {}).items():
                    self.send_header(name, value)
                self.send_header("content-length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            do_GET = do_POST = do_PATCH = do_DELETE = answer

            def log_message(self, *args: Any) -> None:
                pass

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(
            target=self.server.serve_forever, args=(0.01,), daemon=True
        ).start()
        self.base_url = f"http://127.0.0.1:{self.server.server_port}"

    def calls(self) -> List[str]:
        return [request["call"] for request in self.received]

    def body(self, index: int = 0) -> Any:
        body = self.received[index]["body"]
        return json.loads(body) if body else None

    def close(self) -> None:
        self.stopped.set()
        self.server.shutdown()
        self.server.server_close()


def ok(data: Any, **more: Any) -> Dict[str, Any]:
    return {"body": {"success": True, "data": data, "request_id": "req_1", **more}}


def failure(
    status: int,
    code: str,
    *,
    retry_after: Optional[str] = None,
    param: Optional[str] = None,
) -> Dict[str, Any]:
    error = {"code": code, "message": f"It was {code}."}
    if param:
        error["param"] = param
    return {
        "status": status,
        "headers": {} if retry_after is None else {"retry-after": retry_after},
        "body": {
            "success": False,
            "error": error,
            "cost_usd": 0,
            "request_id": "req_bad",
        },
    }


@pytest.fixture
def serve():
    started: List[FakeApi] = []

    def start(*answers: Any) -> FakeApi:
        api = FakeApi(list(answers))
        started.append(api)
        return api

    yield start
    for api in started:
        api.close()


Serve = Callable[..., FakeApi]
