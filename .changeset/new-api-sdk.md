---
"stophy": major
---

The client is new, for the new Stophy API. Code written for 1.x has to change.

- A method returns the data itself: `(await stophy.scrape("https://example.com")).markdown`. `replyOf(result)` gives `cost_usd`, `request_id` and `warnings`.
- Options and fields have the API's own names, like `only_main_content`.
- `findTools` and `tool` replace `parsers` and `parsed`.
- `crawl` and `batchScrape` wait for the job and return all its pages. `startCrawl`, `getCrawl`, `waitCrawl` and `cancelCrawl` do one step each, and a batch has the same four.
- Browsers and monitors have methods. `request` calls any other endpoint.
- Every failure is a `StophyError`, network failures too. It has `code`, `message`, `status`, `request_id`, `param`, `retry_after` and `job_id`.
- A call is sent again only when that can't charge you twice. The API has no `Idempotency-Key`, so `idempotencyKey` is gone.
- `readWebhook` checks a webhook's signature and returns its event.
- Removed: `extract`, `browser.task`, `logs`, `limits`, `signup` and `endpoints`.
