# How to write a page

Developers read these pages, and so do their agents. Say each thing once, where the reader needs it.

## Truth

- A number comes from the API's code or a real response.
- An example is a call you ran. Show the response you received. If you shorten it, say so in the code block's title and mark a cut string with `…`.
- Write what works today. Nothing planned.

## The order of a page

1. One sentence that says what it does.
2. List the tasks a reader can do.
3. A request that runs, in curl, TypeScript, Python and the CLI, in that order. Every tab sends the same request. Leave out a tab that doesn't exist.
4. The actual response, then `<Setup />` for the Playground and quickstart. Skip setup for guides that receive events.
5. Give a task its own section when it has an example. Otherwise explain the option in its table row.
6. The options in a table: field, default, what it does.
7. Limits and errors.

## Words

- Write to the developer as "you". Use the terms they see in their code.
- Explain when to use a feature, what to send and where to find the result.
- Send a request. The API returns a response. Reserve “answer” for a question.
- No slogans, no "easy", "fast", "powerful" or "seamless", no em dashes, no filler.
- Headings are in sentence case and name the task, like "Ask a question".
- Prices are in dollars.

## Parts

- `<CodeGroup>` for one request in several languages, `<Steps>` for a setup in order, `<Tabs>` for one setup in several clients.
- `<Warning>` only for something that loses money, data or a secret.
- A table when the reader looks one thing up, a list for a few facts.

## Frontmatter

`title`, `description` of 100 to 160 characters, and `icon`. Add `sidebarTitle` only when the sidebar needs a different name.

## Introduction and brand

Start with two sentences across the description and body. Put agent setup and a first API call before the product cards. Reuse the product examples, then link to more tasks and resources.

Use the Stophy wordmark and S mark on the dark site. Use Satoshi for headings, Switzer for reading and system monospace for code. Keep the label above the title grey so the selected page stands out. Use native Mintlify controls and responsive columns. Check the layout at 390, 820 and 1400 px.
