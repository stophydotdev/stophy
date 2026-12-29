import { afterEach, beforeEach, expect, setSystemTime, test } from "bun:test";
import { readWebhook } from "../../packages/typescript/src/index";

const SECRET = "whsec_test";
const SIGNED_AT = 1_800_000_000;
const BODY =
  '{"event_id":"evt_1","type":"job.page","id":"crawl_1","kind":"crawl","data":[{"index":0,"markdown":"Caf\\u00e9 é"}],"metadata":null}';
const DIGEST = "4fa56102b4e395892cdaba7d7267e6ed724e8e24b393191849e52284ba55b6a0";
const SIGNATURE = `t=${SIGNED_AT},v1=${DIGEST}`;

beforeEach(() => {
  setSystemTime(SIGNED_AT * 1000);
});
afterEach(() => {
  setSystemTime();
});

test("a webhook signed by Stophy gives its event", async () => {
  const event = await readWebhook(BODY, SIGNATURE, SECRET);
  expect(event).toMatchObject({ type: "job.page", data: [{ markdown: "Café é" }] });
  const twoSignatures = `t=${SIGNED_AT},v1=${"0".repeat(64)},v1=${DIGEST}`;
  expect((await readWebhook(BODY, twoSignatures, SECRET)).event_id).toBe("evt_1");
});

test("a webhook the live API sent is read", async () => {
  setSystemTime(1_798_519_413_764);
  const body =
    '{"data":[],"event_id":"evt_34b114ea1ac548df926d0f4a84b56cfc","id":"crawl__3fwWXuwU835ntUd","kind":"crawl","metadata":null,"type":"job.started"}';
  const signature =
    "t=1798519413,v1=69b7bd40ed9b52bcc3823326ccd68fdd988b4ce892c6e1486ae8ebedb6fbe55b";
  expect(await readWebhook(body, signature, SECRET)).toMatchObject({
    type: "job.started",
    id: "crawl__3fwWXuwU835ntUd",
    kind: "crawl",
  });
});

test("anything else is refused", async () => {
  const invalid = { code: "invalid_signature" };
  const bad = [
    undefined,
    "",
    "v1=",
    `t=${SIGNED_AT}`,
    `t=${SIGNED_AT + 1},v1=${DIGEST}`,
    `${SIGNATURE}0`,
    `${SIGNATURE}zz`,
    `${SIGNATURE}=x`,
  ];
  for (const signature of bad) {
    expect(readWebhook(BODY, signature, SECRET)).rejects.toMatchObject(invalid);
  }
  expect(readWebhook(`${BODY} `, SIGNATURE, SECRET)).rejects.toMatchObject(invalid);
  expect(readWebhook(BODY, SIGNATURE, "whsec_other")).rejects.toMatchObject(invalid);
  expect(readWebhook(BODY, SIGNATURE, "")).rejects.toThrow(TypeError);
});

test("an old webhook is refused, so it can't be replayed", async () => {
  setSystemTime((SIGNED_AT + 300) * 1000);
  expect((await readWebhook(BODY, SIGNATURE, SECRET)).event_id).toBe("evt_1");
  setSystemTime((SIGNED_AT + 301) * 1000);
  expect(readWebhook(BODY, SIGNATURE, SECRET)).rejects.toThrow("more than 5 minutes ago");
});
