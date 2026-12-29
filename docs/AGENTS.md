# Stophy docs

The Mintlify site for docs.stophy.dev. Pages are MDX files, and `docs.json` holds the navigation and the redirects. Merging to `main` publishes.

## Layout

- Documentation holds product guides and account pages. SDKs holds the overview, languages and AI frameworks. API reference holds HTTP details and endpoints. Build with AI holds agent setup, MCP, CLI and skills.
- Keep shared examples in `snippets/<product>-example.mdx`. Reuse the Scrape, Search, Site tools and Browsers examples in the introduction. Keep setup in `snippets/setup.mdx` and MCP tabs in `snippets/clients.mdx`.
- Use `docs.json` and Mintlify components first. Reserve `style.css` for brand details they cannot express. No custom JavaScript.

- Each feature has one page at the top level, like `scrape.mdx`. Add a section before you add a page.
- `api-reference/openapi.json` is the only source of the endpoint pages. It is written by hand. A field that changes in the API changes there and on the feature's page.
- `api-reference/introduction.mdx` and `api-reference/errors.mdx` are written by hand.

Each fact has one home. Link to it from other pages.

| Fact | Home |
| --- | --- |
| Prices | `pricing.mdx` |
| Rate limits, times and sizes | `limits.mdx` |
| Error codes | `api-reference/errors.mdx` |
| API keys, usage and receipts | `account.mdx` |
| Private mode | `scrape.mdx` |
| Webhook bodies and signatures | `webhooks.mdx` |
| Old names and removed features | `moving-from-the-old-api.mdx` |

## Rules

- A page you remove or rename gets a redirect in `docs.json`, straight to a live page. Never point one redirect at another.
- Never use a redirect's `source` as a new page's address. Browsers remember the old redirect.
- `/mcp` belongs to Mintlify, so no page can use it.

## Checks

`npx mint@latest validate` and `npx mint@latest broken-links` must pass. From the repo root, `bun scripts/check-text.ts` must pass too. Run every example you change, and follow `STYLE.md`.
