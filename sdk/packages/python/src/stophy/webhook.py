from __future__ import annotations

import hashlib
import hmac
import json
import time
from typing import Optional, Union

from .errors import StophyError
from .types import WebhookEvent

TOLERANCE_SECONDS = 300


def read_webhook(body: Union[str, bytes], signature: Optional[str], secret: str) -> WebhookEvent:
    """Check that a webhook came from Stophy, and return its event.

    body is the raw request body, before any JSON parsing. signature is the
    Stophy-Signature header. Raises StophyError with code "invalid_signature" when the
    signature is wrong or more than 5 minutes old.
    """
    if not secret:
        raise ValueError("read_webhook needs your webhook signing secret")
    raw = body.encode() if isinstance(body, str) else body
    parts = [part.strip().partition("=") for part in (signature or "").split(",")]
    signed_at = next((value for name, _, value in parts if name == "t"), "")
    expected = hmac.new(secret.encode(), f"{signed_at}.".encode() + raw, hashlib.sha256)
    digest = expected.hexdigest().encode()
    given = [value.encode() for name, _, value in parts if name == "v1"]
    if not any(hmac.compare_digest(digest, value) for value in given):
        raise _refused("This webhook was not signed with your secret.")
    if abs(time.time() - int(signed_at)) > TOLERANCE_SECONDS:
        raise _refused("This webhook was signed more than 5 minutes ago.")
    return json.loads(raw)


def _refused(message: str) -> StophyError:
    return StophyError(message, code="invalid_signature", status=0)
