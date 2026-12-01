---
"stophy": patch
"@stophy/cli": patch
---

Remove `isTruncated` from scrape, parse, crawl and batch results. A cut page still has `nextOffset` and a `warning`.
