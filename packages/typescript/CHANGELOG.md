# stophy

## 4.0.1

### Patch Changes

- Update the README with API key setup, image search, and examples for reading pages and transcripts.

## 4.0.0

### Major Changes

- The client is new, for the new Stophy API. Code written for 1.x has to change.

  - A method returns the data itself: `(await stophy.scrape("https://example.com")).markdown`. `replyOf(result)` gives `cost_usd`, `request_id` and `warnings`.
  - Options and fields have the API's own names, like `only_main_content`.
  - `findTools` and `tool` replace `parsers` and `parsed`.
  - `crawl` and `batchScrape` wait for the job and return all its pages. `startCrawl`, `getCrawl`, `waitCrawl` and `cancelCrawl` do one step each, and a batch has the same four.
  - Browsers and monitors have methods. `request` calls any other endpoint.
  - Every failure is a `StophyError`, network failures too. It has `code`, `message`, `status`, `request_id`, `param`, `retry_after` and `job_id`.
  - A call is sent again only when that can't charge you twice. The API has no `Idempotency-Key`, so `idempotencyKey` is gone.
  - `readWebhook` checks a webhook's signature and returns its event.
  - Removed: `extract`, `browser.task`, `logs`, `limits`, `signup` and `endpoints`.

Versions 2.0.0 to 3.1.0 were already used on npm, so this release is 4.0.0.

## 1.5.0

### Minor Changes

- 517817d: Read a crawl or batch as it finishes with `stophy.crawlResults(id)` and `stophy.batchScrapeResults(id)`. Each is an async iterator that reads one status page at a time from the job's checkpoint, waits at the live tail, stops when the job ends, and takes `checkpoint`, `signal`, `timeoutMs` and `onCheckpoint` to resume, cancel or bound the wait. The Python client has the same `crawl_results` and `batch_scrape_results`, sync and async.

### Patch Changes

- a569deb: Honor results iterator timeouts while pages are available and return the last consumed checkpoint on timeout.

## 1.4.2

### Patch Changes

- 355e937: Keep the SDK recovery key and unknown outcome when a lost write is followed by a rejection or an unreadable success response. Publish the Windows CLI executable alongside its ZIP so the PowerShell installer can download and verify it.
- 85d8504: The TypeScript and Python SDKs keep the request ID from the API error body when a response header disagrees.
- 7b52ac4: The response types now match the API. Scrape, search, map, parse, and the starts and cancels of crawl, batch and extract jobs no longer have top-level `costUsd`, `creditsUsed` or `requestId`; the cost is the `x-cost-usd` header, and scrape and parse also keep it in `data.metadata.costUsd`. Extract results can report `success: false` when the job fails.
- 2133fe0: Stop replaying writes when the API cannot recover a lost response. Keep one key across retries when the API supports it.

## 1.4.1

### Patch Changes

- 8af3fe2: The README and description use the new Stophy line and a shorter guide.

## 1.4.0

### Minor Changes

- 5e37286: The parser names and the response types match the live API. `search.developer` is new, `search` takes `scrapeLimit`, twelve parsers are new, `extract` and `parse` no longer require a body, and results carry `costUsd`.

  The API already refuses everything below, so no working call stops working, but code that names these no longer compiles:

  - `EndpointCatalog`, `ExtractInputSchema1` and `ExtractInputSchema2` are gone from the exported types.
  - `parsed("company", ...)` is gone: the `company` parser no longer exists.
  - `search` no longer takes the categories `developer` and `gov`, nor `domainTools`, `toolDetail` and `threatProtection`.
  - `scrape` and `batch.scrape` no longer take `domainTools`, `crawl` no longer takes `ignoreRobotsTxt`, and `signup` no longer takes `scopes`.
  - `cacheState` can now also be `stale`, and an extract `status` can now also be `failed`, so a `switch` over them needs a new case.
  - In `BrowserTaskStatusResponse`, the values in `result.fields` can now be `null`.

### Patch Changes

- 59f3c85: Errors keep the API's `code`, `retryable`, request id and extra fields. A permanent `sourceChanged` is tried once, `profileBusy` is retried, and the CLI signs up after `freeLimit` and `apiKeyRequired`.
- 8d6c1d8: The `google-scholar` parser is gone from the parser types, because the API no longer offers it.
- 59f3c85: Every `POST` made with an API key carries an `Idempotency-Key`, the same on every retry, so a retry after a lost answer or a timeout cannot run a call twice. Pass `{ idempotencyKey }` as the second argument to choose it, or set `Idempotency-Key` in `headers`. A call with `zeroDataRetention` that is not a crawl or a batch scrape is not sent again after a lost answer: it throws the lost attempt's error with `outcomeUnknown` set. A `POST` that ends with no answer throws the same error as before, with the key on it as `idempotencyKey`. The TypeScript SDK retries a timed-out attempt when the call carries an API key. Aborting a call stops the wait between retries.

## 1.3.0

### Minor Changes

- 30e26b5: The client matches Stophy API v1. The site methods such as `stophy.youtube.search` are gone. Call `scrape`, `search`, `map`, `crawl`, `batch.scrape`, `extract`, `parse` and the account methods, and read a site with `stophy.parsed(parser, url, options)`, which sends scrape's json format with that parser. `crawl.status`, `crawl.cancel`, `batch.scrape.status`, `batch.scrape.cancel` and `extract.result` take `{ id }`, and the status calls also take `cursor`. `StophyError` reads the flat error body: `message`, `code` and `retryAfterSeconds`, with `requestId` from the response header. The types `Usage`, `Logs`, `LogsQuery` and `LogEntry` are no longer exported. `key.revoke` and the cancel calls are not retried, so a lost reply never turns a revoke into a 401.

## 1.2.2

### Patch Changes

- 2e7ea8e: `WebSearchData`, `WebSearchResponse` and the other `WebSearch*` types now describe `/v1/web/search`. They were aliases of the Google search types, which hid the real web search types.

## 1.2.1

### Patch Changes

- 642e494: The package links point to github.com/stophydotdev/stophy, where the source now lives. `stophy init` installs the agent skills from there.

## 1.2.0

### Minor Changes

- `craigslist.search`, `luma.events`, `luma.event`, `realtor.search`, `realtor.property` and `expedia.hotels` are new.
- Breaking: `reddit.discussions` no longer takes or returns `cursor`, and Reddit results no longer have `postKarma`, `commentKarma` or `isVerified`, because the API stopped returning them.

## 3.1.0

### Minor Changes

- adad79e: `web.scrape` takes `urls`, 2 to 10 pages in one call, and returns `results` in order. `web.search` takes `language`, `after` and `before`. The client also gains `chatgpt.search`, `gemini.search` and the scrape `linkStyle` option.

### Patch Changes

- ca656ba: `google.flights` takes `currency` and returns `url`, the Google Flights page for the search, and `priceCurrency` follows the currency. Each catalog source has `kind`: `aiAnswers` or `site`.

## 3.0.1

### Patch Changes

- 298f178: The default timeout is 70 seconds, so calls that read a site you pick, or ask ChatGPT or Gemini, are no longer cut off at 30.

## 3.0.0

### Major Changes

- ea5679f: The client follows the live API. Web scrape, parse, map, contacts, crawl and batch, web images, Glassdoor company reviews and salaries, Yelp search, business and reviews, Amazon reviews, and X profile posts are new. `web.search` and `web.news` now call their own endpoints: `web.search` takes `limit` and `scrapeResults` instead of `page`, and `web.news` no longer takes `topic`, `language` or `page`. `google.news` takes `page` up to 10. The endpoints the API removed are gone, so `google.aiMode`, `google.shopping` and `google.jobs` no longer have methods.

## 2.0.0

### Major Changes

- 1efd853: The client follows the live API. Facebook pages, posts, comments and Marketplace, and X profiles and posts are new. The endpoints the API removed are gone, so YouTube charts, hashtag, related and channel search, Microsoft ads, Pinterest ads, Google videos, Reddit domain and Instagram search no longer have methods.

## 1.0.8

### Patch Changes

- 2690531: Follow the new API. Every request names things as the response does: send a link or an id, such as `videoUrl` or `videoId`, `placeUrl` or `placeId`, `userUrl` or `username`, and exactly one of the pair. `sortBy` is now `sort`, and a few filters are renamed. Search, news, images, maps, Play, flights and trends now live under `google`, and `transcript` is now `youtube.transcript`, `instagram.transcript` and `tiktok.transcript`. Amazon search, product, bestsellers and suggest are new. Page-numbered results no longer return `hasMore`: ask for the next page until `results` is empty. Most calls cost 1 credit, some cost 2, and long lists cost 1 credit per 10 results.
- 8398d41: Airbnb, Booking, company career pages, Threads, Trustpilot and eBay are new. Search stays and read a listing and its reviews with `airbnb.search`, `airbnb.listing` and `airbnb.reviews`. Search hotels and read one with `booking.search`, `booking.hotel` and `booking.hotel.reviews`. List a company's open jobs from its own job board with `careers.jobs` and `careers.job`. Read Threads with `threads.profile`, `threads.profile.posts` and `threads.post`. Check a company with `trustpilot.search`, `trustpilot.company` and `trustpilot.company.reviews`. Search eBay with `ebay.search` and `ebay.item`. Each call costs 1 credit.

## 1.0.7

### Patch Changes

- 5e54488: `limit` is gone. Each call returns one page from the site. Page-numbered methods take `page` and return `page` and `hasMore`; the others return the site's own `cursor` to pass back. `meta.ads.page` takes `advertiser`.

## 1.0.6

### Patch Changes

- b2fb8e6: Add google.search, google.news, google.images, google.shopping, google.aiMode, ai.answer, linkedin.people.search and linkedin.companies.search. web.search and web.news keep working and call the same searches.

## 1.0.5

### Patch Changes

- 305d224: Add methods and types for App Store, Google Play, Indeed, Tripadvisor and Walmart. Walmart search costs 5 credits and Walmart product 3, the rest cost 1. `transcript` costs 2 credits when the video has captions, and otherwise 2 plus 1 per 10 seconds of audio, up to 30 minutes. It now returns `transcribedSeconds` for the audio it had to transcribe.

## 1.0.4

### Patch Changes

- a28723f: Follow the API we ship. The client now covers only the endpoints the API serves, so the types and methods for the rest are gone. `tiktok.profile` and `instagram.profile` return their list in `results` and page with `limit` and `cursor`. On `instagram.profile` the post count is now `posts`, where it was `postCount`. Only web search works without a key. New input and output fields follow the API, including `mediaType` on Meta ads.

## 1.0.3

### Patch Changes

- 6166fbf: Follow the latest API. `email.verify` replaces `email.check`, `email.find` takes `domain` and an optional name, and `web.contacts` is gone. New output fields on airbnb, flights, rightmove and meta ads, `keyless` replaces `free` in search rows, and cursor paging with `limit` has no gaps.

## 1.0.2

### Patch Changes

- ce89546: Follow the flat v1 API. Responses are `{ success, data, creditsUsed, requestId }` with a flat `data`. New `transcript`, `suggest`, `ads.search`, `ads.ad`, `ads.advertisers`, `google.trends` and `finance.stock` methods; `ads.*`, `suggest` and `google.trends` take `network`, `source` and `by` with matching types. Removed the markdown `format` option and every endpoint the API no longer serves.

## 1.0.1

### Patch Changes

- 1d5bed6: New package description and keywords, and README examples for YouTube transcripts, Reddit, Google Maps reviews and Amazon products.

## 1.0.0

### Major Changes

- Every endpoint is generated from the live Stophy API. Call `stophy.youtube.search({ query })` and the same shape for every catalog endpoint.
- The old YouTube-only methods are gone: the `kids` and `music` namespaces, the hand-written YouTube methods, and `credits()`.
- The API key is optional. Without one, `web.search`, `youtube.search`, and `youtube.transcript` work on the free limit; other endpoints throw `StophyError` with code `unauthorized`.
- Errors include `retryable` and `retryAfterSeconds`. A `Retry-After` over 60 seconds throws right away instead of waiting.
- Requests time out after 30 seconds by default (`timeoutMs`) and send `User-Agent: stophy-typescript/<version>` outside browsers.
- `@hey-api/client-fetch` is no longer a runtime dependency.

## 0.3.0

### Minor Changes

- 4f9bbc4: Add YouTube Music and YouTube Kids SDK methods, switch suggestions to the POST API, and tighten response envelope/data types so stable API fields are required while upstream-variable fields remain nullable.

## 0.2.1

### Patch Changes

- 7aac084: Align generated response and request types with the API's normalized payloads, including discriminated video requests and richer search, channel, playlist, comments, and live-chat context.

## 0.2.0

### Minor Changes

- ffe672c: Add ergonomic endpoint helpers, environment-based configuration, and a modular client architecture while preserving existing object-style calls.
