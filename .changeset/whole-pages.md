---
"@stophy/cli": minor
---

Every result prints whole. The CLI no longer cuts results over 8,000 characters or saves them in `.stophy/` for you. Use `-o FILE` to save a result, or `--max-chars N` to cut a page in `stophy scrape`.
