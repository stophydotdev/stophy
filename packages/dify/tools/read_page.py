from collections.abc import Generator, Mapping
from typing import Any

from dify_plugin import Tool
from dify_plugin.entities.tool import ToolInvokeMessage

from stophy_call import respond, whole


def part(page: Mapping[str, Any], start: int, most: int) -> dict[str, Any]:
    text = str(page.get("markdown", ""))
    if start == 0 and len(text) <= most:
        return dict(page)
    end = min(start + most, len(text))
    if end < len(text):
        space = next((at for at in range(end - 1, start, -1) if text[at].isspace()), None)
        end = end if space is None else space
    cut = {**page, "markdown": text[start:end], "total_chars": len(text)}
    return {**cut, "next_start": end} if end < len(text) else cut


class ReadPageTool(Tool):
    def _invoke(self, tool_parameters: dict[str, Any]) -> Generator[ToolInvokeMessage, None, None]:
        url = str(tool_parameters["url"]).strip()
        most = whole(tool_parameters.get("max_chars"))
        if most is None:
            most = 40_000
        start = whole(tool_parameters.get("start")) or 0
        if most < 1 or start < 0:
            raise ValueError("max_chars must be 1 or more, and start 0 or more.")
        yield from respond(self, lambda stophy: part(stophy.scrape(url), start, most))
