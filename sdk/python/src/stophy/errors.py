from __future__ import annotations

from typing import Optional


class StophyError(Exception):
    """A call that failed.

    code is the API's own code, like "blocked", or one from this client:
    "connection_failed" (nothing was sent), "no_reply" (it may have run and been charged),
    "wait_timeout" (the job still runs, and job_id is its id) and "invalid_signature"
    (a webhook that Stophy did not sign).
    retry_after is in seconds.
    """

    def __init__(
        self,
        message: str,
        *,
        code: str,
        status: int,
        request_id: Optional[str] = None,
        param: Optional[str] = None,
        retry_after: Optional[float] = None,
        job_id: Optional[str] = None,
    ) -> None:
        super().__init__(message)
        self.message = message
        self.code = code
        self.status = status
        self.request_id = request_id
        self.param = param
        self.retry_after = retry_after
        self.job_id = job_id
