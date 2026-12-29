# langchain-stophy

## 2.1.0

- `StophyReadPage` returns up to 40,000 characters by default. Set `max_chars` to change the size. Pass `next_start` as `start` to continue. Each part is a separate paid read.

## 2.0.0

- The tools use `stophy` 4 and the new Stophy API. Each one needs an API key.
- Inputs have the API's own names and values, like `sort="price_low"` and `status="for_sale"`. `StophyWebSearch` takes `tbs` in place of `time`.
- `StophyJobSearch` searches LinkedIn, because the new API has no Indeed tool. `posted` replaces `date_posted`, and `remote` is gone.
- `StophyReadPage` reads web pages, not PDFs.

## 1.0.1

- The README prices each tool in dollars, as the API does.
