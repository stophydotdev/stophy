import { describe, expect, test } from "bun:test";
import { generateText, isStepCount } from "ai";
import { MockLanguageModelV4 } from "ai/test";
import {
  homeSearch,
  jobSearch,
  placeSearch,
  productSearch,
  readPage,
  redditSearch,
  webSearch,
} from "../src/index";

const envelope = {
  success: true,
  data: {
    web: [{ title: "Bun", url: "https://bun.com", description: "A fast runtime", position: 1 }],
    items: [],
    markdown: "One two three four",
    metadata: {
      url: "https://bun.com/docs",
      source_url: "https://bun.com/docs",
      status_code: 200,
      proxy_used: "standard" as const,
    },
  },
  cost_usd: 0.001,
  request_id: "req_1",
};

function fakeStophy() {
  const requests: Request[] = [];
  const fetch = async (input: string, init: RequestInit) => {
    requests.push(new Request(input, init));
    return Response.json(envelope);
  };
  return { requests, options: { apiKey: "st_test", fetch, maxRetries: 0 } };
}

const usage = {
  inputTokens: { total: 1, noCache: 1, cacheRead: 0, cacheWrite: 0 },
  outputTokens: { total: 1, text: 1, reasoning: 0 },
};

describe("Stophy tools", () => {
  test("send the input to the endpoint and return its data", async () => {
    const { requests, options } = fakeStophy();
    const controller = new AbortController();

    const data = await webSearch(options).execute?.(
      { query: "bun runtime", tbs: "qdr:w" },
      { toolCallId: "call_1", messages: [], abortSignal: controller.signal, context: {} },
    );

    expect(data).toEqual(envelope.data);
    const request = requests[0];
    expect(new URL(request?.url ?? "").pathname).toBe("/v1/search");
    expect(await request?.json()).toEqual({ query: "bun runtime", tbs: "qdr:w" });
    expect(request?.headers.get("authorization")).toBe("Bearer st_test");
  });

  test("each site tool runs its Stophy tool", async () => {
    const { requests, options } = fakeStophy();
    const call = { toolCallId: "call_1", messages: [], context: {} };
    const reddit = { query: "bun", subreddit: "javascript", sort: "newest", time: "week" } as const;
    const place = { query: "coffee", location: "Austin, TX", open_now: true };
    const product = { query: "earbuds", max_price: 50, sort: "price_low" } as const;
    const job = { query: "data analyst", posted: "week" } as const;
    const home = { location: "Austin, TX", min_bedrooms: 3 };

    const page = await readPage(options).execute?.({ url: "https://bun.com/docs" }, call);
    expect(await redditSearch(options).execute?.(reddit, call)).toEqual(envelope.data);
    await placeSearch(options).execute?.(place, call);
    await productSearch(options).execute?.(product, call);
    await jobSearch(options).execute?.(job, call);
    await homeSearch(options).execute?.(home, call);

    expect(page).toMatchObject(envelope.data);
    expect(new Set(requests.map(({ url }) => new URL(url).pathname))).toEqual(
      new Set(["/v1/scrape"]),
    );
    expect(await Promise.all(requests.map((request) => request.json()))).toEqual([
      { url: "https://bun.com/docs" },
      { tool: { provider: "reddit", capability: "search", options: reddit } },
      { tool: { provider: "google_maps", capability: "search", options: place } },
      { tool: { provider: "amazon", capability: "search", options: product } },
      { tool: { provider: "linkedin", capability: "jobs", options: job } },
      { tool: { provider: "zillow", capability: "search", options: home } },
    ]);
  });

  test("a long page comes in parts that join into the whole page", async () => {
    const { options } = fakeStophy();
    const call = { toolCallId: "call_1", messages: [], context: {} };
    const read = (input: { max_chars?: number; start?: number }) =>
      readPage(options).execute?.({ url: "https://bun.com/docs", ...input }, call);

    expect(await read({})).toEqual(envelope.data);
    expect(await read({ max_chars: 9 })).toMatchObject({
      markdown: "One two",
      total_chars: 18,
      next_start: 7,
    });
    expect(await read({ start: 7, max_chars: 3 })).toMatchObject({
      markdown: " th",
      next_start: 10,
    });
    const last = await read({ start: 7 });
    expect(last).toMatchObject({ markdown: " three four", total_chars: 18 });
    expect(last).not.toHaveProperty("next_start");
    expect(await read({ start: 99 })).toMatchObject({ markdown: "", total_chars: 18 });
  });

  test("run inside a generateText loop", async () => {
    const { requests, options } = fakeStophy();
    const model = new MockLanguageModelV4({
      doGenerate: [
        {
          content: [
            {
              type: "tool-call",
              toolCallId: "call_1",
              toolName: "webSearch",
              input: JSON.stringify({ query: "bun runtime" }),
            },
          ],
          finishReason: { unified: "tool-calls", raw: undefined },
          usage,
          warnings: [],
        },
        {
          content: [{ type: "text", text: "Bun is a fast runtime." }],
          finishReason: { unified: "stop", raw: undefined },
          usage,
          warnings: [],
        },
      ],
    });

    const result = await generateText({
      model,
      prompt: "What is Bun?",
      tools: { webSearch: webSearch(options) },
      stopWhen: isStepCount(2),
    });

    expect(result.text).toBe("Bun is a fast runtime.");
    expect(result.steps[0]?.toolResults[0]?.output).toEqual(envelope.data);
    expect(requests).toHaveLength(1);
  });
});
