# Stophy for Dify

Give a Dify agent access to the web or pass search results and page text between workflow nodes. The plugin includes seven tools. Each returns JSON.

[Source code](https://github.com/stophydotdev/stophy/tree/main/packages/dify)

## Install and connect

1. [Sign up for Stophy](https://stophy.dev/signup) and [create an API key](https://stophy.dev/dashboard/api-keys).
2. In Dify, open **Plugins**, find **Stophy** in the Marketplace, and install it.
3. Open the plugin, select **Authorize**, and paste your key. Dify checks the key before saving it.

## Read a page in a workflow

Use **Read Page** when you already know the URL. This example checks whether you can register `example.com`.

1. In a workflow or chatflow, add a **Read Page** tool node.
2. Set **URL** to `https://www.iana.org/help/example-domains`. Leave **Most characters** and **Start** empty.
3. Run the node. In its `json` output, look for the `markdown` field. The text starts with `# Example Domains`.
4. Add an LLM node and insert the **Read Page** node's `json` output into its prompt with Dify's variable picker. Ask the model to answer from the page.

> Can I register example.com? Quote the sentence that answers the question.

The answer should include this sentence from IANA.

> They are not available for registration or transfer.

## Search before reading

For an agent, enable **Web Search** and **Read Page**. Ask it to find the official PostgreSQL 18 release notes and summarize the migration instructions.

For a workflow, use **Web Search** with **Query** set to `PostgreSQL 18 release notes` and **Only these sites** set to `postgresql.org`. Inspect the `web` list in the JSON output. Pass the selected result's `url` to **Read Page**.

## Choose a tool

| Tool | What you get |
| --- | --- |
| Web Search | Ranked links with titles and descriptions |
| Read Page | Page text as Markdown |
| Reddit Search | Posts with scores and comment counts |
| Place Search | Google Maps places with ratings and opening hours |
| Product Search | Amazon listings with prices and ratings |
| Job Search | LinkedIn openings with companies and locations |
| Home Search | Zillow listings with prices, bedrooms, and bathrooms |

## Read a long page

**Read Page** returns up to 40,000 characters by default. Set **Most characters** to request a smaller part. If the output includes `next_start`, use the same URL and pass that value as **Start**. Append each part's `markdown` in order. Stop when `next_start` is absent.

Reuse the saved output if several nodes need the same text.

## API key and network access

Dify stores your key as a secret credential. Allow outbound HTTPS connections to `https://api.stophy.dev`. The plugin sends the key in the `Authorization` header and sends tool inputs only to Stophy. For **Read Page**, Stophy fetches the URL on your behalf.

The plugin does not store or log your key, inputs, or results. Dify may retain workflow data according to your workspace settings. See the [plugin privacy policy](https://github.com/stophydotdev/stophy/blob/main/packages/dify/PRIVACY.md).

## Upgrade an existing workflow

### Version 0.3.0

**Read Page** now splits long pages into parts. If your workflow needs the entire page, [handle continuation](#read-a-long-page) before passing the result to the next node.

### Version 0.2.0

Version 0.1.0 stopped working. Upgrade the plugin and keep your existing Stophy API key.

- Update field mappings to use the API's `snake_case` names.
- Select the **Time** filter again in **Web Search**.
- **Job Search** now uses LinkedIn instead of Indeed. Select the **Posted** filter again and remove any mapping for the old remote filter.

## Support

[Open an issue](https://github.com/stophydotdev/stophy/issues) or email [support@stophy.dev](mailto:support@stophy.dev).
