from collections.abc import Generator
from typing import Any

from dify_plugin import Tool
from dify_plugin.entities.tool import ToolInvokeMessage

from stophy_call import domains, respond, text, whole


class WebSearchTool(Tool):
    def _invoke(self, tool_parameters: dict[str, Any]) -> Generator[ToolInvokeMessage, None, None]:
        p = tool_parameters
        options: dict[str, Any] = {
            "limit": whole(p.get("limit")),
            "tbs": text(p.get("tbs")),
            "include_domains": domains(p.get("include_domains")),
        }
        given = {name: value for name, value in options.items() if value is not None}
        yield from respond(self, lambda stophy: stophy.search(str(p["query"]), **given))
