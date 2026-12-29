# Stophy CLI

Search the web, save pages as Markdown, and extract data from documents in your terminal. Use `--json` to pass results to a script.

[CLI guide](https://docs.stophy.dev/install-cli) · [API keys](https://stophy.dev/dashboard/api-keys) · [Pricing](https://docs.stophy.dev/pricing)

## Install and sign in

```sh
npm install -g @stophy/cli
stophy login
```

Check that the code in your browser matches the one in your terminal before you approve. Run `stophy status` to check your sign-in.

## Find a source and read it

Can you register `example.com`? Search IANA's site and read the first match.

```sh
stophy search "IANA example domains" --include-domains iana.org --limit 1 --read
```

The CLI prints the source URL followed by the page text. [IANA](https://www.iana.org/help/example-domains) says the domains "are not available for registration or transfer."

Omit `--read` to review the links and descriptions first.

## Save a page or document

If you have the URL, use `scrape` directly. This saves the Markdown to `domains.md` in your current directory.

```sh
stophy scrape "https://www.iana.org/help/example-domains" -o domains.md
```

For a document, use `parse`. This example reads only pages 2 and 3 of a PDF.

```sh
stophy parse "https://www.irs.gov/pub/irs-pdf/fw9.pdf" --pages 2-3 -o instructions.md
```

To preview text, add `--max-chars 5000` to either command. If more text remains, the CLI prints the `--start` value for the next part. Each part is a new paid read. If you need the full text, save it once and search the file locally.

## Find images and their sources

```sh
stophy search "James Webb Carina Nebula" --sources images --limit 3 --json -o images.json
```

Each entry in `data.images` has the source page in `url` and the direct image link in `image`. Use [jq](https://jqlang.org/) to print both columns.

```sh
jq -r '.data.images[] | [.url, .image] | @tsv' images.json
```

The CLI writes results to stdout and the request summary to stderr. Use `--json` for the full response. Omit `--start` and `--max-chars` in JSON mode.

## Choose a command

| Task | Command |
| --- | --- |
| List URLs on a site | `stophy map "https://docs.stripe.com" --search webhooks` |
| Read up to three linked pages | `stophy crawl "https://bun.com/docs/bundler" --limit 3` |
| Save a screenshot | `stophy scrape "https://example.com" --formats screenshot -o page.png` |
| List Reddit tools and options | `stophy tool reddit` |
| Find top Reddit posts this month | `stophy tool reddit search --query "mechanical keyboard" --sort top --time month` |
| Check scheduled alerts | `stophy monitor list` |

Run `stophy --help` for the full list or `stophy search --help` for one command's options and examples.

## Use a browser

When a page requires interaction, run `stophy browser open "https://example.com"`. Copy the browser ID and use the numbers next to the controls in the latest output.

For example, if the ID is `br_123` and the link is numbered `1`, run `stophy browser act br_123 "click 1"`. Close the session with `stophy browser close br_123` as soon as you finish.

## Other ways to sign in

- On a remote machine, set `NO_OPEN_BROWSER=1` and open the sign-in link on your own device.
- If you already have a key, run `stophy login --api-key` and paste it at the prompt.
- In CI, load `STOPHY_API_KEY` from your secret store. It takes precedence over a saved key. Set `STOPHY_BASE_URL` to use a different API endpoint.

## Set up a coding agent

Run `stophy init` to sign in and install [agent skills](https://docs.stophy.dev/install-skill). If Claude Code is installed, setup can add the [MCP server](https://docs.stophy.dev/install-mcp) with your Stophy API key. Use `stophy init --skip-mcp` to skip that step.

## Build from source

From the root of the [Stophy repository](https://github.com/stophydotdev/stophy), run the following command with Rust installed.

```sh
cargo install --locked --path apps/cli
```
