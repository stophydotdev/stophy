---
"@stophy/cli": minor
---

Clearer help, and commands that match the MCP server.

- `stophy tool <site>` lists a site's tools, options and prices. `stophy tools` still works.
- `stophy monitor create`, `list`, `update` and `delete`. `update` changes, pauses or resumes a monitor, and `list <id>` shows its last answer. `add` and `remove` still work.
- `stophy scrape` and `stophy parse` read a long page in parts with `--max-chars` and `--start`.
- Each command's help says when to use it, with examples.
