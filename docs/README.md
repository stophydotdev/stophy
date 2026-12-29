# Stophy docs

The source of [docs.stophy.dev](https://docs.stophy.dev), built with [Mintlify](https://mintlify.com). Merging to `main` publishes it.

## See it on your machine

```bash
npx mint@latest dev
```

Before you open a pull request, run `npx mint@latest validate` and `npx mint@latest broken-links`.

## The API reference

`api-reference/openapi.json` is written by hand, and Mintlify makes one page for each operation in it. Change it when the API changes. Nothing generates it.

[AGENTS.md](./AGENTS.md) has the layout and the rules, and [STYLE.md](./STYLE.md) says how to write a page.
