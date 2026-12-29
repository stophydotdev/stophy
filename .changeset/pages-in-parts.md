---
"@stophy/ai-sdk": minor
---

`readPage` returns a long page in parts of 40,000 characters, so it doesn't fill the model's context. Set `max_chars` for smaller parts. When a reply has `next_start`, send it as `start` to get the next part.
