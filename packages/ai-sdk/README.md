# @stophy/ai-sdk

Search, read, and act on the web. These are Stophy tools for the [Vercel AI SDK](https://ai-sdk.dev).

## Install

```bash
npm install @stophy/ai-sdk ai zod
```

## Example

```ts
import { generateText, stepCountIs } from "ai";
import { readPage, webSearch } from "@stophy/ai-sdk";

const { text } = await generateText({
  model: "openai/gpt-5-mini",
  prompt: "What changed in the latest Bun release?",
  tools: { webSearch: webSearch(), readPage: readPage() },
  stopWhen: stepCountIs(5),
});
```

The model searches, picks a page, reads it and answers. Give it only the tools it needs: `webSearch` and `readPage` cover most questions, and the five site tools help when the answer lives on one site.

## Tools

| Tool            | What the model gets                                   | Price per call             |
| --------------- | ----------------------------------------------------- | -------------------------- |
| `webSearch`     | Ranked pages with title, url and description          | $0.001 for each 10 results |
| `readPage`      | A page as markdown                                    | $0.001                     |
| `redditSearch`  | Reddit posts with score and comment count             | $0.001                     |
| `placeSearch`   | Google Maps places with rating, reviews and hours     | $0.001                     |
| `productSearch` | Amazon products with price, rating and reviews        | $0.001                     |
| `jobSearch`     | LinkedIn jobs with company, location and salary       | $0.001                     |
| `homeSearch`    | Zillow homes for sale or rent with price, beds, baths | $0.001                     |

`readPage` returns a long page in parts of 40,000 characters. Set `max_chars` for smaller ones. When a reply has `next_start`, send it as `start` to get the next part. Each part is a new paid read.

The five site tools each run one Stophy site tool and return its data. An empty list or an error costs nothing.

## API key

Each tool reads `STOPHY_API_KEY` from the environment. Every tool needs one. Get a key at [stophy.dev/signup](https://stophy.dev/signup).

To pass a key or client options, hand them to the tool: `webSearch({ apiKey: process.env.STOPHY_KEY, timeoutMs: 30_000 })`.

## Errors and retries

The tools call the [`stophy`](https://www.npmjs.com/package/stophy) client, so a failed call throws its `StophyError`, and the AI SDK hands the message to the model as a tool error. The client tries again, twice by default, only when that can't charge you twice. Set `maxRetries` to change that.

## Every other source

Stophy has more than 100 site tools, for YouTube, TikTok, Booking, the App Store and more. Find one with `findTools` in the `stophy` client and run it with `tool` from your own AI SDK tool.

## Docs

- [Vercel AI SDK guide](https://docs.stophy.dev/integrations/vercel-ai-sdk) shows how to write your own search tool with `tool()` and zod and call it in `generateText`.
- [Pricing](https://docs.stophy.dev/account/pricing) lists what each call costs.

## License

MIT
