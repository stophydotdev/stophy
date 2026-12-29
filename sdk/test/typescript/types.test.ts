import { expect, test } from "bun:test";
import type { Stophy } from "../../packages/typescript/src/index";

async function typed(stophy: Stophy) {
  const text: string = (await stophy.scrape("https://a.com")).markdown;
  const page = await stophy.scrape("https://a.com", { formats: ["html"] });
  const html: string | undefined = page.html;
  // @ts-expect-error -- markdown is not certain when other formats are asked for
  const missing: string = page.markdown;
  const { items } = await stophy.crawl("https://a.com");
  const seen = items.map((item) => (item.error ? item.error.message : item.metadata.url));
  const { remaining } = await stophy.crawl("https://a.com", { zero_data_retention: true });
  const { lines } = await stophy.tool<{ lines: string[] }>("youtube", "transcript", { video: "x" });
  // @ts-expect-error -- a crawl does not take the premium proxy
  await stophy.crawl("https://a.com", { scrape_options: { proxy: "premium" } });
  // @ts-expect-error -- option names are the API's own
  await stophy.scrape("https://a.com", { onlyMainContent: true });
  return [text, html, missing, seen, remaining, lines];
}

test("the types above compile", () => {
  expect(typed).toBeInstanceOf(Function);
});
