# Stophy for the Vercel AI SDK

Give your model tools to search the web and read pages as Markdown. You can also call a tool directly when you already know which page to read.

## Install

These examples use Node.js 22 or later and AI SDK 7.

```bash
npm install @stophy/ai-sdk ai@7 zod
```

[Create a Stophy API key](https://stophy.dev/dashboard/api-keys). Put it in a local `.env` file and add that file to `.gitignore`. Keep the key on the server.

```dotenv
STOPHY_API_KEY=st_your_api_key
```

## Preview a page without a model

Save this as `preview.mjs` and run `node --env-file=.env preview.mjs`.

```ts
import { readPage } from "@stophy/ai-sdk";

const part = await readPage().execute?.(
  { url: "https://www.iana.org/help/example-domains", max_chars: 19 },
  { toolCallId: "preview", messages: [], context: {} },
);
if (part && "markdown" in part) {
  console.log(part.markdown);
  console.log(part.next_start);
}
```

```text
# Example Domains

18
```

`readPage` returns up to 40,000 characters by default. This preview stops at whitespace before the 19-character limit. To continue, pass the same URL with `start` set to `next_start` (18 here). Stop when `next_start` is absent. Each part is a [separate paid read](https://docs.stophy.dev/pricing).

## Let a model find the source

Add `AI_GATEWAY_API_KEY` to `.env` for this [Vercel AI Gateway](https://vercel.com/docs/ai-gateway) example. Save it as `agent.mjs` and run `node --env-file=.env agent.mjs`.

```ts
import { generateText, stepCountIs } from "ai";
import { readPage, webSearch } from "@stophy/ai-sdk";

const { text } = await generateText({
  model: "openai/gpt-5-mini",
  prompt: "Find IANA's example domains page. Can I register example.com? Quote the answer and link to the page.",
  tools: { webSearch: webSearch(), readPage: readPage() },
  stopWhen: stepCountIs(5),
});

console.log(text);
```

The model has up to five steps to search, read, and answer. Check the quote against [IANA's page](https://www.iana.org/help/example-domains).

## Choose tools

| Tool | What it returns |
| --- | --- |
| `webSearch` | Ranked web results with URLs, titles, and descriptions |
| `readPage` | Page text as Markdown |
| `redditSearch` | Reddit posts with scores and comment counts |
| `placeSearch` | Google Maps listings with ratings, review counts, and hours |
| `productSearch` | Amazon products with prices, ratings, and links |
| `jobSearch` | LinkedIn jobs with company, location, and salary when listed |
| `homeSearch` | Zillow listings with prices, bedrooms, and bathrooms |

For other sites, use `findTools` and `tool` in the [TypeScript SDK](https://docs.stophy.dev/typescript#find-a-site-tool).

## Settings and errors

Pass client options to each tool that needs them. For example, `webSearch({ timeoutMs: 30_000, maxRetries: 0 })` sets a 30-second timeout and disables retries. Use `apiKey` to override `STOPHY_API_KEY`.

A direct call can throw [`StophyError`](https://docs.stophy.dev/typescript#errors). In a model loop, the AI SDK passes the tool error back to the model. If the response never arrived, [check the charge](https://docs.stophy.dev/api-reference/errors#when-a-charge-is-not-known) before making another request.

[Integration guide](https://docs.stophy.dev/ai-sdk) · [MIT license](https://github.com/stophydotdev/stophy/blob/main/LICENSE)
