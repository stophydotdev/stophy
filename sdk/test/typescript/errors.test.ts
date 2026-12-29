import { expect, test } from "bun:test";
import { Stophy, StophyError } from "../../packages/typescript/src/index";
import { fakeApi, failure, ok } from "./fake-api";

const errorOf = async (call: Promise<object>) => {
  const error: unknown = await call.catch((error) => error);
  if (error instanceof StophyError) return error;
  throw new Error("Expected a StophyError");
};
const now = { "retry-after": "0" };

test("an error carries what the API said", async () => {
  using api = await fakeApi([failure(429, "rate_limited", { "retry-after": "61" }, "limit")]);
  const error = await errorOf(api.stophy.search("bun"));
  expect({ ...error, message: error.message }).toMatchObject({
    code: "rate_limited",
    message: "It was rate_limited.",
    status: 429,
    request_id: "req_bad",
    param: "limit",
    retry_after: 61,
  });
  expect(api.received).toHaveLength(1);
});

test("a call the API refused for free is sent again", async () => {
  using api = await fakeApi([
    failure(429, "rate_limited", now),
    failure(502, "upstream_unavailable", now),
    ok({ markdown: "ok" }),
  ]);
  expect((await api.stophy.scrape("https://a.com")).markdown).toBe("ok");
  expect(api.received).toHaveLength(3);
});

test("a paid call whose reply is lost is never sent again", async () => {
  using dropped = await fakeApi(["drop"]);
  const lost = await errorOf(dropped.stophy.scrape("https://a.com"));
  expect(lost).toMatchObject({ code: "no_reply", status: 0 });
  expect(lost.message).toContain("may have run and been charged");
  expect(dropped.received).toHaveLength(1);

  using gateway = await fakeApi([{ status: 502, body: "<html>" }]);
  expect(await errorOf(gateway.stophy.search("a"))).toMatchObject({
    code: "no_reply",
    status: 502,
  });
  expect(gateway.received).toHaveLength(1);

  using unresolved = await fakeApi([failure(503, "charge_unresolved", now)]);
  expect((await errorOf(unresolved.stophy.search("a"))).code).toBe("charge_unresolved");
  expect(unresolved.received).toHaveLength(1);

  using slow = await fakeApi(["hang"], { timeoutMs: 30 });
  expect((await errorOf(slow.stophy.scrape("https://a.com"))).code).toBe("no_reply");
  expect(slow.received).toHaveLength(1);
});

test("steps that may have run are not run twice", async () => {
  using api = await fakeApi([failure(502, "upstream_unavailable", now)]);
  await errorOf(api.stophy.act("br", [{ type: "press", key: "Enter" }]));
  await errorOf(api.stophy.scrape("https://a.com", { actions: [{ type: "press", key: "Enter" }] }));
  await errorOf(api.stophy.request("POST", "/v1/browsers/br/act", { actions: [] }));
  expect(api.received).toHaveLength(3);
});

test("request sends a write once, however its method is spelled", async () => {
  using api = await fakeApi([failure(503, "charge_unresolved", now)]);
  // @ts-expect-error -- JavaScript callers can write the method in lowercase
  await errorOf(api.stophy.request("post", "/v1/scrape", { url: "https://a.com" }));
  await errorOf(api.stophy.request("DELETE", "/v1/profiles/p"));
  expect(api.calls()).toEqual(["POST /v1/scrape", "DELETE /v1/profiles/p"]);
});

test("only the signal is read from a call's options", async () => {
  using api = await fakeApi([failure(502, "upstream_unavailable", now)]);
  const { signal } = new AbortController();
  const call = { signal, once: false, method: "GET", path: "/v1/usage" };
  const always = { signal, once: true };
  await errorOf(api.stophy.act("br", [{ type: "press", key: "Enter" }], call));
  await errorOf(
    api.stophy.scrape("https://a.com", { actions: [{ type: "press", key: "Enter" }] }, call),
  );
  await errorOf(
    api.stophy.search(
      "a",
      { scrape_options: { actions: [{ type: "press", key: "Enter" }] } },
      call,
    ),
  );
  await errorOf(api.stophy.request("DELETE", "/v1/profiles/p", undefined, call));
  await errorOf(api.stophy.stopBrowser("br", always));
  expect(api.calls()).toEqual([
    "POST /v1/browsers/br/act",
    "POST /v1/scrape",
    "POST /v1/search",
    "DELETE /v1/profiles/p",
    "DELETE /v1/browsers/br",
    "DELETE /v1/browsers/br",
    "DELETE /v1/browsers/br",
  ]);
});

test("request never sends the key to another host", async () => {
  using api = await fakeApi([
    { status: 307, body: "", headers: { location: "http://127.0.0.2:1/x" } },
  ]);
  for (const path of [".evil.test/x", "https://evil.test/x", "//evil.test/x", "@evil.test/x", ""]) {
    expect(api.stophy.request("GET", path)).rejects.toThrow(TypeError);
  }
  expect(api.received).toHaveLength(0);
  expect(await errorOf(api.stophy.request("GET", "/x"))).toMatchObject({
    code: "no_reply",
    status: 307,
  });
});

test("a key with a character no key has is refused, and never shown", () => {
  const make = () => new Stophy({ apiKey: "st_secret\nvalue" });
  expect(make).toThrow(StophyError);
  expect(make).toThrow(expect.objectContaining({ message: expect.not.stringContaining("secret") }));
  expect(() => new Stophy({ apiKey: " st_test\n" })).not.toThrow();
});

test("a free read is sent again after a lost reply", async () => {
  using api = await fakeApi(["drop", ok({ id: "c", status: "queued" })]);
  expect((await api.stophy.getCrawl("c")).id).toBe("c");
  expect(api.received).toHaveLength(2);
});

test("a server that cannot be reached is an error of the same class", async () => {
  const stophy = new Stophy({ baseUrl: "http://127.0.0.1:1", maxRetries: 0 });
  expect(await errorOf(stophy.search("a"))).toMatchObject({ code: "connection_failed", status: 0 });
});

test("the caller's own signal stops a call with its own reason", async () => {
  using api = await fakeApi(["hang"]);
  const reason = new Error("changed my mind");
  const call = api.stophy.scrape("https://a.com", {}, { signal: AbortSignal.abort(reason) });
  expect(call).rejects.toBe(reason);
});
