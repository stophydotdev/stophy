import type { Tool } from "ai" with { "resolution-mode": "import" };
import { tool } from "ai";
import type { Page, SearchResults, StophyOptions, ToolData } from "stophy" with {
  "resolution-mode": "import",
};
import { Stophy } from "stophy";
import { z } from "zod";

export type { StophyOptions };

const webSearchInput = z.object({
  query: z.string().min(1).max(400).describe("What to search for."),
  limit: z.number().int().min(1).max(100).optional().describe("Most results to return."),
  tbs: z
    .enum(["qdr:d", "qdr:w", "qdr:m", "qdr:y"])
    .optional()
    .describe("Only pages from the past day, week, month or year. Leave out for any time."),
  include_domains: z
    .array(z.string())
    .max(50)
    .optional()
    .describe("Only pages from these sites, such as reddit.com."),
});

export function webSearch(
  options?: StophyOptions,
): Tool<z.infer<typeof webSearchInput>, SearchResults> {
  const stophy = new Stophy(options);
  return tool({
    description:
      "Search the web. Returns ranked pages with title, url and description. Use readPage to get the full text of one.",
    inputSchema: webSearchInput,
    execute: ({ query, ...input }, { abortSignal }) =>
      stophy.search(query, input, { signal: abortSignal }),
  });
}

const readPageInput = z.object({
  url: z.string().describe("The page to read, such as https://bun.com/docs."),
  max_chars: z
    .number()
    .int()
    .min(1)
    .optional()
    .describe("Most characters to return. Default 40000."),
  start: z
    .number()
    .int()
    .nonnegative()
    .optional()
    .describe("Where to start in the text. Send next_start from the last part."),
});

export type PagePart = Page & { markdown: string; total_chars?: number; next_start?: number };

function part(page: Page & { markdown: string }, start: number, most: number): PagePart {
  const text = [...page.markdown];
  if (start === 0 && text.length <= most) return page;
  let end = Math.min(start + most, text.length);
  if (end < text.length) {
    for (let i = end - 1; i > start; i--) {
      if (/\s/.test(text[i] ?? "")) {
        end = i;
        break;
      }
    }
  }
  return {
    ...page,
    markdown: text.slice(start, end).join(""),
    total_chars: text.length,
    ...(end < text.length && { next_start: end }),
  };
}

export function readPage(options?: StophyOptions): Tool<z.infer<typeof readPageInput>, PagePart> {
  const stophy = new Stophy(options);
  return tool({
    description:
      "Read a web page and return its text as markdown. A long page comes in parts: when there is a next_start, send it as start to get the next part. Each part is a new paid read.",
    inputSchema: readPageInput,
    execute: async ({ url, max_chars = 40_000, start = 0 }, { abortSignal }) =>
      part(await stophy.scrape(url, {}, { signal: abortSignal }), start, max_chars),
  });
}

function siteTool<Input extends z.ZodType<Record<string, string | number | boolean | undefined>>>(
  options: StophyOptions | undefined,
  description: string,
  inputSchema: Input,
  provider: string,
  capability: string,
): Tool<z.infer<Input>, ToolData> {
  const stophy = new Stophy(options);
  return tool({
    description,
    inputSchema,
    execute: (input: z.infer<Input>, { abortSignal }): Promise<ToolData> =>
      stophy.tool(provider, capability, input, { signal: abortSignal }),
  });
}

const redditSearchInput = z.object({
  query: z.string().min(1).describe("Words to find."),
  subreddit: z.string().optional().describe("Only this subreddit, such as typescript."),
  sort: z.enum(["relevance", "hot", "top", "newest", "comments"]).optional(),
  time: z.enum(["hour", "day", "week", "month", "year", "all"]).optional(),
});

export function redditSearch(
  options?: StophyOptions,
): Tool<z.infer<typeof redditSearchInput>, ToolData> {
  return siteTool(
    options,
    "Search Reddit posts to read what people say about a product, place or topic. Returns posts with title, text, score and comment count.",
    redditSearchInput,
    "reddit",
    "search",
  );
}

const placeSearchInput = z.object({
  query: z.string().min(1).describe("What to find, such as coffee."),
  location: z.string().min(1).describe("Where, such as Austin, TX."),
  open_now: z.boolean().optional().describe("Only places open right now."),
});

export function placeSearch(
  options?: StophyOptions,
): Tool<z.infer<typeof placeSearchInput>, ToolData> {
  return siteTool(
    options,
    "Find places on Google Maps, such as restaurants, shops or clinics near a location. Returns name, address, rating, review count and hours.",
    placeSearchInput,
    "google_maps",
    "search",
  );
}

const productSearchInput = z.object({
  query: z.string().min(1).describe("What to buy, such as wireless earbuds."),
  max_price: z.number().positive().optional().describe("Highest price in the store's currency."),
  sort: z
    .enum(["relevance", "price_low", "price_high", "rating", "newest", "best_sellers"])
    .optional(),
});

export function productSearch(
  options?: StophyOptions,
): Tool<z.infer<typeof productSearchInput>, ToolData> {
  return siteTool(
    options,
    "Search Amazon products. Returns title, price, rating and link.",
    productSearchInput,
    "amazon",
    "search",
  );
}

const jobSearchInput = z.object({
  query: z.string().min(1).describe("Role or skill, such as data analyst."),
  location: z.string().optional().describe("City, region or country."),
  posted: z.enum(["day", "week", "month"]).optional().describe("Only jobs this new."),
});

export function jobSearch(options?: StophyOptions): Tool<z.infer<typeof jobSearchInput>, ToolData> {
  return siteTool(
    options,
    "Search public job posts on LinkedIn. Returns title, company, location, salary when shown and link.",
    jobSearchInput,
    "linkedin",
    "jobs",
  );
}

const homeSearchInput = z.object({
  location: z.string().min(1).describe("City, ZIP code or neighborhood, such as Austin, TX."),
  status: z.enum(["for_sale", "for_rent", "sold"]).optional(),
  min_price: z.number().int().nonnegative().optional().describe("Lowest price in US dollars."),
  max_price: z.number().int().nonnegative().optional().describe("Highest price in US dollars."),
  min_bedrooms: z.number().int().nonnegative().optional(),
});

export function homeSearch(
  options?: StophyOptions,
): Tool<z.infer<typeof homeSearchInput>, ToolData> {
  return siteTool(
    options,
    "Search US homes for sale or rent on Zillow. Returns address, price, beds, baths, size and link.",
    homeSearchInput,
    "zillow",
    "search",
  );
}
