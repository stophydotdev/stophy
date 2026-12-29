---
"@stophy/cli": major
---

Rebuild the CLI for the new API. It is one native program, and `npm install -g @stophy/cli` brings the one for your system: macOS and Linux on x64 and arm64, and Windows on x64.

- Results print as readable text, the same at a terminal and in a pipe. A result over 8,000 characters is saved in `.stophy/` and the first part is shown with the path. `-o FILE` saves everything, and `--json` prints the API's exact answer.
- `stophy tools <site>` finds a site tool and `stophy tool <site> <name> --option value` runs it. This replaces `endpoints`, `describe`, `parsers` and `scrape --parser`.
- New: `parse` takes a local file, `search --read` adds each page's text, `browser open`, `act` and `close` drive a real browser, and `monitor add`, `list` and `remove` watch a page or a search.
- `extract`, `agent`, `batch` and the other removed commands say what to use instead.
- `stophy mcp` no longer runs a local server. Connect your agent to `https://api.stophy.dev/mcp`.
- A saved login keeps working. Every call now needs a key.
