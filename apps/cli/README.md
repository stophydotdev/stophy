# Stophy CLI

Search, read and act on the web from your terminal or any coding agent.

```sh
npm install -g @stophy/cli
stophy login
```

```sh
stophy search rust web frameworks --limit 5
stophy scrape https://example.com
stophy map https://example.com --search pricing
stophy crawl https://docs.example.com --limit 20
stophy parse report.pdf --pages 1-5
```

Run `stophy --help` for every command, and `stophy <command> --help` for its options.

## Site tools

A tool gets clean data from one site. Name a site to see its tools, options and prices for free. Then run one.

```sh
stophy tool reddit
stophy tool reddit search --query rust --sort top
```

## Output

- You get readable text, the same at a terminal and in a pipe.
- Every result prints whole. `-o FILE` saves it to a file instead, and `-o page.png` saves a screenshot.
- `--max-chars 5000` prints only the first part of a page or document, and says which `--start` gets the next one. Each part is a new paid read, so use `-o` when you need it all.
- `--json` prints the API's exact answer. A crawl puts all its pages in one answer.
- Counts and costs go to stderr.
- Nothing is written to disk unless you add `-o`, except a screenshot, which goes in `.stophy/`.

## Browser

```sh
stophy browser open https://example.com
stophy browser act br_123 "write 2 hello" "click 3"
stophy browser close br_123
```

The page text shows a number for everything you can click or fill in. Steps use those numbers.

## Sign in

`stophy login` prints a link and a code. Approve it in any browser. Set `NO_OPEN_BROWSER=1` to stop it from opening one.

`stophy login --api-key` asks for a key you already have, or reads it from stdin. Scripts can set `STOPHY_API_KEY` from a secret store. `STOPHY_BASE_URL` points the CLI at another API.

## Coding agents

`stophy init` signs you in, installs the Stophy skills and adds the MCP server to Claude Code with your key.

## Build from source

```sh
cargo install --locked --path cli
```

## Docs

[The CLI guide](https://docs.stophy.dev/install-cli) and [prices](https://docs.stophy.dev/pricing).
