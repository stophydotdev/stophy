# Stophy for TypeScript and JavaScript

Search the web, turn a URL into Markdown or JSON, and crawl a site with the [Stophy API](https://docs.stophy.dev). The SDK runs on Node.js 20.3 or later, Bun, and Deno.

## Installation

```bash
npm install stophy
```

## Read a page

[Create an API key](https://stophy.dev/dashboard/api-keys). Put it in a local `.env` file and keep that file out of Git.

```dotenv
STOPHY_API_KEY=st_your_api_key
```

Save this as `example.mjs`. The client reads `STOPHY_API_KEY` from the environment.

```ts
import { Stophy } from "stophy";

const stophy = new Stophy();
const page = await stophy.scrape("https://www.iana.org/help/example-domains");
console.log(page.markdown.split("\n")[0]);
```

Run it with Node.js 20.6 or later. If your shell already exports the key, use `node example.mjs` on any supported Node version.

```bash
node --env-file=.env example.mjs
```

The first line of Markdown is `# Example Domains`. To try another example, replace the lines after `const stophy = new Stophy();`.

## Search one site

Use `include_domains` to find PostgreSQL's own release notes. The SDK returns the results directly.

```ts
const { web = [] } = await stophy.search("PostgreSQL 18 release notes", {
  include_domains: ["postgresql.org"],
  limit: 3,
});

for (const result of web) console.log(result.title, result.url);
```

## Find images

`image` is the direct image URL. Use `url` to link back to the source page.

```ts
const { images = [] } = await stophy.search("James Webb Carina Nebula", {
  sources: ["images"],
  limit: 3,
});

for (const result of images) console.log(result.image, result.url);
```

## Get a video transcript

Use `stophy.findTools("youtube transcript")` to look up the available options. When you know the provider and capability, call the tool directly.

```ts
const transcript = await stophy.tool("youtube", "transcript", {
  video: "jNQXAC9IVRw",
});
console.log(transcript.text);
```

## Read multiple pages

Use [batchScrape](https://docs.stophy.dev/crawl#read-a-list-of-links) for a list of URLs. Use [crawl](https://docs.stophy.dev/crawl) to follow links from a starting page. Both wait for the job to finish. Check each item for an error before using its contents.

```ts
const batch = await stophy.batchScrape([
  "https://www.postgresql.org/docs/17/release-17.html",
  "https://www.postgresql.org/docs/18/release-18.html",
]);

for (const item of batch.items) {
  console.log(item.error ? item.error.message : item.metadata.title);
}
```

## Handle errors

Catch `StophyError` and check `code`. For invalid input, `param` identifies the field to fix.

- If a wait times out, the job continues. Pass `error.job_id` to `waitCrawl` or `waitBatchScrape` to resume.
- If the response never arrives, [check the receipt](https://docs.stophy.dev/api-reference/errors#when-a-charge-is-not-known) before repeating the request.
- To inspect warnings and the request ID after a successful scrape, import `replyOf` from `stophy` and pass it the original `page` object.

See the [TypeScript guide](https://docs.stophy.dev/typescript) for client settings, the [method list](https://docs.stophy.dev/sdks#methods) for browsers and monitors, and [webhooks](https://docs.stophy.dev/webhooks#check-the-signature) for signature verification.

## License

MIT
