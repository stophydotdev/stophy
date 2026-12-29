from collections.abc import Callable, Generator, Mapping
from typing import Any

from dify_plugin import Tool
from dify_plugin.entities.tool import ToolInvokeMessage
from stophy import Stophy, StophyError


def respond(
    tool: Tool, call: Callable[[Stophy], Mapping[str, Any]]
) -> Generator[ToolInvokeMessage, None, None]:
    try:
        with Stophy(tool.runtime.credentials.get("api_key")) as stophy:
            data = call(stophy)
    except StophyError as error:
        raise ValueError(str(error)) from None
    yield tool.create_json_message(dict(data))


def respond_tool(
    tool: Tool, provider: str, capability: str, **options: Any
) -> Generator[ToolInvokeMessage, None, None]:
    given = {name: value for name, value in options.items() if value is not None}
    yield from respond(tool, lambda stophy: stophy.tool(provider, capability, **given))


def text(value: Any) -> str | None:
    return str(value).strip() or None if value is not None else None


def whole(value: Any) -> int | None:
    if not text(value):
        return None
    number = float(value)
    if not number.is_integer():
        raise ValueError(f"{value} is not a whole number.")
    return int(number)


def amount(value: Any) -> float | None:
    return float(value) if text(value) else None


def domains(value: Any) -> list[str] | None:
    names = [name.strip() for name in str(value or "").split(",") if name.strip()]
    return names or None
