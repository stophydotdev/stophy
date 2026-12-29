# How to write a page

Developers read these pages, and so do their agents. Say each thing once, where the reader needs it.

## Truth

- A number comes from the API's code or a real answer.
- An example is a call you ran. Paste the answer you got. If you shorten it, say so in the code block's title and mark a cut string with `…`.
- Write what works today. Nothing planned.

## The order of a page

1. One sentence that says what it does.
2. A request that runs, in curl, TypeScript, Python and the CLI, in that order. Every tab sends the same request. Leave out a tab that doesn't exist.
3. The real answer.
4. One section for each thing a reader does.
5. The options in a table: field, default, what it does.
6. Limits and errors.

## Words

- Use short, common words. Talk to the reader as "you", in the present tense.
- One idea in a sentence. Say who does what.
- One name for each thing: a key, an answer, a crawl.
- No slogans, no "easy", "fast" or "powerful", no em dashes, no filler.
- Headings are in sentence case and name the task, like "Ask a question".
- A colon goes before a list or an example.
- Prices are in dollars.

## Parts

- `<CodeGroup>` for one request in several languages, `<Steps>` for a setup in order, `<Tabs>` for one setup in several clients.
- `<Warning>` only for something that loses money, data or a secret.
- A table when the reader looks one thing up, a list for a few facts.

## Frontmatter

`title`, `description` of 100 to 160 characters, and `icon`. Add `sidebarTitle` only when the sidebar needs a different name.
