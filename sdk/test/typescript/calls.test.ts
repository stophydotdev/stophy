import { expect, test } from "bun:test";
import { replyOf, type Stophy } from "../../packages/typescript/src/index";
import { fakeApi, ok } from "./fake-api";

const sent = async (use: (stophy: Stophy) => Promise<object>) => {
  using api = await fakeApi([ok({ ok: 1 })]);
  await use(api.stophy);
  const [request] = api.received;
  return [request?.call, request?.body === "" ? undefined : JSON.parse(request?.body ?? "")];
};

test("each method sends the API's own path and names", async () => {
  expect(await sent((s) => s.scrape("https://a.com", { only_main_content: false }))).toEqual([
    "POST /v1/scrape",
    { url: "https://a.com", only_main_content: false },
  ]);
  expect(await sent((s) => s.search("bun", { sources: ["news"], limit: 3 }))).toEqual([
    "POST /v1/search",
    { query: "bun", sources: ["news"], limit: 3 },
  ]);
  expect(
    await sent((s) => s.tool("youtube", "transcript", { video: "x" }, { max_age: 0 })),
  ).toEqual([
    "POST /v1/scrape",
    {
      tool: { provider: "youtube", capability: "transcript", options: { video: "x" } },
      max_age: 0,
    },
  ]);
  expect(await sent((s) => s.map("https://a.com", { search: "docs" }))).toEqual([
    "POST /v1/map",
    { url: "https://a.com", search: "docs" },
  ]);
  expect(await sent((s) => s.parse("https://a.com/a.pdf", { pages: "1-2" }))).toEqual([
    "POST /v1/parse",
    { url: "https://a.com/a.pdf", pages: "1-2" },
  ]);
  expect(await sent((s) => s.startCrawl("https://a.com", { limit: 2 }))).toEqual([
    "POST /v1/crawl",
    { url: "https://a.com", limit: 2 },
  ]);
  expect(await sent((s) => s.getCrawl("crawl/1", { cursor: "9" }))).toEqual([
    "GET /v1/crawl/crawl%2F1?cursor=9",
    undefined,
  ]);
  expect(await sent((s) => s.cancelCrawl("c"))).toEqual(["DELETE /v1/crawl/c", undefined]);
  expect(await sent((s) => s.startBatchScrape(["https://a.com"], { timeout: 5000 }))).toEqual([
    "POST /v1/batch/scrape",
    { urls: ["https://a.com"], timeout: 5000 },
  ]);
  expect(await sent((s) => s.getBatchScrape("b"))).toEqual(["GET /v1/batch/scrape/b", undefined]);
  expect(await sent((s) => s.cancelBatchScrape("b"))).toEqual([
    "DELETE /v1/batch/scrape/b",
    undefined,
  ]);
  expect(await sent((s) => s.createBrowser())).toEqual(["POST /v1/browsers", {}]);
  expect(await sent((s) => s.getBrowser("br"))).toEqual(["GET /v1/browsers/br", undefined]);
  expect(await sent((s) => s.listBrowsers())).toEqual(["GET /v1/browsers", undefined]);
  expect(await sent((s) => s.act("br", [{ type: "click", ref: 3 }]))).toEqual([
    "POST /v1/browsers/br/act",
    { actions: [{ type: "click", ref: 3 }] },
  ]);
  expect(await sent((s) => s.stopBrowser("br"))).toEqual(["DELETE /v1/browsers/br", undefined]);
  const monitor = {
    run: { url: "https://a.com" },
    every: "1d",
    webhook: { url: "https://b.com" },
  } as const;
  expect(await sent((s) => s.createMonitor(monitor))).toEqual(["POST /v1/monitor", monitor]);
  expect(await sent((s) => s.getMonitor("m"))).toEqual(["GET /v1/monitor/m", undefined]);
  expect(await sent((s) => s.listMonitors({ cursor: "2" }))).toEqual([
    "GET /v1/monitor?cursor=2",
    undefined,
  ]);
  expect(await sent((s) => s.updateMonitor("m", { paused: true, alert: null }))).toEqual([
    "PATCH /v1/monitor/m",
    { paused: true, alert: null },
  ]);
  expect(await sent((s) => s.deleteMonitor("m"))).toEqual(["DELETE /v1/monitor/m", undefined]);
  expect(await sent((s) => s.usage({ by: "endpoint" }))).toEqual([
    "GET /v1/usage?by=endpoint",
    undefined,
  ]);
  expect(await sent((s) => s.receipt("req_1"))).toEqual(["GET /v1/usage/req_1", undefined]);
  expect(await sent((s) => s.request("POST", "/v1/profiles", { name: "shop" }))).toEqual([
    "POST /v1/profiles",
    { name: "shop" },
  ]);
});

test("a method returns the data, and replyOf gives the rest of the reply", async () => {
  const warnings = [{ code: "partial", message: "One page is missing." }];
  using api = await fakeApi([ok({ markdown: "# Hi" }, { cost_usd: 0.001, warnings })]);
  const page = await api.stophy.scrape("https://a.com");
  expect(Object.entries(page)).toEqual([["markdown", "# Hi"]]);
  expect(replyOf(page)).toMatchObject({ request_id: "req_1", cost_usd: 0.001, warnings });
  expect(() => replyOf({ ...page })).toThrow(TypeError);
  expect(api.received[0]?.headers.authorization).toBe("Bearer st_test");
  expect(api.received[0]?.headers["user-agent"]).toStartWith("stophy-typescript/");
});

test("findTools returns the list itself, and usage has no envelope", async () => {
  using api = await fakeApi([
    ok({ tools: [{ provider: "reddit" }] }),
    { body: { balance_usd: 2, usage: [] }, headers: { "x-request-id": "req_2" } },
  ]);
  const tools = await api.stophy.findTools("reddit");
  expect(tools.map(({ provider }) => provider)).toEqual(["reddit"]);
  expect(JSON.parse(api.received[0]?.body ?? "")).toEqual({ query: "reddit", sources: ["tools"] });
  const usage = await api.stophy.usage();
  expect(usage.balance_usd).toBe(2);
  expect(replyOf(usage).request_id).toBe("req_2");
});

test("parse uploads a file with its name and its options", async () => {
  using api = await fakeApi([ok({ markdown: "Hi" })]);
  await api.stophy.parse(new File(["a,b"], "table.csv"), { ocr: "off" });
  const [request] = api.received;
  expect(request?.headers["content-type"]).toStartWith("multipart/form-data; boundary=");
  expect(request?.body).toContain('name="file"; filename="table.csv"');
  expect(request?.body).toContain('{"ocr":"off"}');
});
