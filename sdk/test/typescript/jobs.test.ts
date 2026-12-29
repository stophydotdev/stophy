import { expect, test } from "bun:test";
import { replyOf, Stophy, StophyError } from "../../packages/typescript/src/index";
import { fakeApi, failure, ok } from "./fake-api";

const started = ok({ id: "crawl_1", status: "queued" }, { cost_usd: 0 });
const page = (index: number) => ({ index, url: `https://a.com/${index}`, markdown: `${index}` });

test("crawl waits, reads every page of results and returns one job", async () => {
  using api = await fakeApi([
    started,
    ok({ id: "crawl_1", status: "running", items: [page(0)], next_cursor: "0" }),
    ok({ id: "crawl_1", status: "completed", items: [page(1)], next_cursor: "1" }),
    ok({ id: "crawl_1", status: "completed", items: [page(2)], total_cost_usd: 0.003 }),
  ]);
  const job = await api.stophy.crawl("https://a.com", { limit: 3 });
  expect(job).toMatchObject({ status: "completed", total_cost_usd: 0.003 });
  expect(job.items.map(({ index }) => index)).toEqual([0, 1, 2]);
  expect(job).not.toHaveProperty("next_cursor");
  expect(replyOf(job).request_id).toBe("req_1");
  expect(api.calls()).toEqual([
    "POST /v1/crawl",
    "GET /v1/crawl/crawl_1",
    "GET /v1/crawl/crawl_1?cursor=0",
    "GET /v1/crawl/crawl_1?cursor=1",
  ]);
});

test("a batch that fails is returned with its error and the pages it read", async () => {
  const error = { code: "internal", message: "It stopped." };
  using api = await fakeApi([
    ok({ id: "batch_1", status: "queued" }),
    ok({ id: "batch_1", status: "failed", items: [page(0)], error }),
  ]);
  const job = await api.stophy.batchScrape(["https://a.com/0"]);
  expect(job).toMatchObject({ status: "failed", error, items: [page(0)] });
  expect(api.calls()[1]).toBe("GET /v1/batch/scrape/batch_1");
});

test("a wait that runs out keeps the job's id", async () => {
  using api = await fakeApi([
    started,
    ok({ id: "crawl_1", status: "running", items: [], next_cursor: "-1" }),
  ]);
  const error = await api.stophy
    .crawl("https://a.com", {}, { waitTimeoutMs: 10 })
    .catch((error) => error);
  expect(error).toBeInstanceOf(StophyError);
  expect(error).toMatchObject({ code: "wait_timeout", job_id: "crawl_1" });
});

test("a wait ends on time while a check hangs, is retried, or reads the last pages", async () => {
  const waitTimeoutMs = 50;
  const late = { code: "wait_timeout", job_id: "crawl_1" };
  const more = ok({ id: "crawl_1", status: "completed", items: [], next_cursor: "0" });
  using hangs = await fakeApi(["hang"]);
  expect(hangs.stophy.waitCrawl("crawl_1", { waitTimeoutMs })).rejects.toMatchObject(late);
  using limited = await fakeApi([failure(429, "rate_limited", { "retry-after": "30" })]);
  expect(limited.stophy.waitCrawl("crawl_1", { waitTimeoutMs })).rejects.toMatchObject(late);
  using endless = await fakeApi([more]);
  expect(endless.stophy.waitCrawl("crawl_1", { waitTimeoutMs })).rejects.toMatchObject(late);
});

test("a wait that ran out is never a success, even if the answer still comes", async () => {
  const stophy = new Stophy({
    fetch: async (_url, { signal }) => {
      await new Promise((resolve) => {
        signal?.addEventListener("abort", resolve);
      });
      const data = { id: "crawl_1", status: "completed", items: [] };
      return Response.json({ success: true, data, request_id: "req_1" });
    },
  });
  expect(stophy.waitCrawl("crawl_1", { waitTimeoutMs: 20 })).rejects.toMatchObject({
    code: "wait_timeout",
    job_id: "crawl_1",
  });
});

test("a check that fails for good keeps the job's id", async () => {
  using api = await fakeApi([started, failure(401, "unauthorized")]);
  const error = await api.stophy.crawl("https://a.com").catch((error) => error);
  expect(error).toMatchObject({ code: "unauthorized", status: 401, job_id: "crawl_1" });
});

test("a private crawl answers in the same call", async () => {
  using api = await fakeApi([ok({ status: "partial", items: [], failed: [], remaining: ["x"] })]);
  const crawl = await api.stophy.crawl("https://a.com", { zero_data_retention: true });
  expect(crawl.remaining).toEqual(["x"]);
  expect(api.received).toHaveLength(1);
});
