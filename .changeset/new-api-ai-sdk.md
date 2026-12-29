---
"@stophy/ai-sdk": major
---

The tools use `stophy` 4 and the new Stophy API. Each one needs an API key.

- Inputs have the API's own names and values, like `include_domains` and `sort: "price_low"`. `webSearch` takes `tbs` in place of `time`.
- `jobSearch` searches LinkedIn, because the new API has no Indeed tool. `posted` replaces `datePosted`, and `remote` is gone.
- `readPage` reads web pages, not PDFs.
