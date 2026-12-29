import { StophyError } from "./errors";
import {
  createSend,
  type Method,
  remember,
  replyOf,
  type Request,
  type Send,
  sleep,
  type StophyOptions,
} from "./transport";
import type {
  BatchScrapeOptions,
  Browser,
  BrowserAction,
  BrowserOptions,
  BrowserPage,
  CancelledJob,
  CrawlOptions,
  Job,
  JobItem,
  JsonObject,
  List,
  MapOptions,
  Monitor,
  MonitorChanges,
  MonitorOptions,
  OpenBrowser,
  Page,
  Paged,
  ParsedFile,
  ParseOptions,
  PrivateCrawl,
  PrivateCrawlOptions,
  Receipt,
  ScrapeOptions,
  SearchOptions,
  SearchResults,
  SiteMap,
  StartedJob,
  Tool,
  ToolData,
  ToolSettings,
  Usage,
  UsageOptions,
} from "./types";

const CRAWL = "/v1/crawl";
const BATCH = "/v1/batch/scrape";
const BROWSERS = "/v1/browsers";
const MONITORS = "/v1/monitor";

export interface CallOptions {
  signal?: AbortSignal;
}

export interface WaitOptions extends CallOptions {
  waitTimeoutMs?: number;
}

export class Stophy {
  readonly #send: Send;

  constructor(options: StophyOptions = {}) {
    this.#send = createSend(options);
  }

  scrape(
    url: string,
    options?: ScrapeOptions & { formats?: undefined },
    call?: CallOptions,
  ): Promise<Page & { markdown: string }>;
  scrape(url: string, options?: ScrapeOptions, call?: CallOptions): Promise<Page>;
  scrape(url: string, options?: ScrapeOptions, call?: CallOptions): Promise<Page> {
    const body = JSON.stringify({ ...options, url });
    const acts = options?.actions !== undefined;
    return this.#send({ method: "POST", path: "/v1/scrape", body, acts, ...call });
  }

  search(query: string, options?: SearchOptions, call?: CallOptions): Promise<SearchResults> {
    const body = JSON.stringify({ ...options, query });
    const acts = options?.scrape_options?.actions !== undefined;
    return this.#send({ method: "POST", path: "/v1/search", body, acts, ...call });
  }

  async findTools(words: string, call?: CallOptions): Promise<Tool[]> {
    const found = await this.search(words, { sources: ["tools"] }, call);
    return remember(found.tools ?? [], replyOf(found));
  }

  tool<Data extends object = ToolData>(
    provider: string,
    capability: string,
    options: JsonObject = {},
    { signal, ...settings }: ToolSettings & CallOptions = {},
  ): Promise<Data> {
    const body = { ...settings, tool: { provider, capability, options } };
    return this.request("POST", "/v1/scrape", body, { signal });
  }

  map(url: string, options?: MapOptions, call?: CallOptions): Promise<SiteMap> {
    return this.request("POST", "/v1/map", { ...options, url }, call);
  }

  parse(source: string | Blob, options?: ParseOptions, call?: CallOptions): Promise<ParsedFile> {
    if (!(source instanceof Blob)) {
      return this.request("POST", "/v1/parse", { ...options, url: source }, call);
    }
    const body = new FormData();
    body.append("file", source);
    body.append("options", JSON.stringify(options ?? {}));
    return this.#send({ method: "POST", path: "/v1/parse", body, ...call });
  }

  crawl(url: string, options: PrivateCrawlOptions, wait?: WaitOptions): Promise<PrivateCrawl>;
  crawl(url: string, options?: CrawlOptions, wait?: WaitOptions): Promise<Job>;
  async crawl(url: string, options?: CrawlOptions | PrivateCrawlOptions, wait?: WaitOptions) {
    const started = await this.request<StartedJob | PrivateCrawl>(
      "POST",
      CRAWL,
      { ...options, url },
      { signal: wait?.signal },
    );
    return "id" in started ? this.waitCrawl(started.id, wait) : started;
  }

  startCrawl(url: string, options?: CrawlOptions, call?: CallOptions): Promise<StartedJob> {
    return this.request("POST", CRAWL, { ...options, url }, call);
  }

  getCrawl(id: string, page?: Paged, call?: CallOptions): Promise<Job> {
    return this.#get(at(CRAWL, id), page, call);
  }

  waitCrawl(id: string, wait?: WaitOptions): Promise<Job> {
    return this.#wait(CRAWL, id, wait);
  }

  cancelCrawl(id: string, call?: CallOptions): Promise<CancelledJob> {
    return this.request("DELETE", at(CRAWL, id), undefined, call);
  }

  async batchScrape(
    urls: string[],
    options?: BatchScrapeOptions,
    wait?: WaitOptions,
  ): Promise<Job> {
    const { id } = await this.startBatchScrape(urls, options, { signal: wait?.signal });
    return this.waitBatchScrape(id, wait);
  }

  startBatchScrape(
    urls: string[],
    options?: BatchScrapeOptions,
    call?: CallOptions,
  ): Promise<StartedJob> {
    return this.request("POST", BATCH, { ...options, urls }, call);
  }

  getBatchScrape(id: string, page?: Paged, call?: CallOptions): Promise<Job> {
    return this.#get(at(BATCH, id), page, call);
  }

  waitBatchScrape(id: string, wait?: WaitOptions): Promise<Job> {
    return this.#wait(BATCH, id, wait);
  }

  cancelBatchScrape(id: string, call?: CallOptions): Promise<CancelledJob> {
    return this.request("DELETE", at(BATCH, id), undefined, call);
  }

  createBrowser(options: BrowserOptions = {}, call?: CallOptions): Promise<OpenBrowser> {
    return this.request("POST", BROWSERS, options, call);
  }

  getBrowser(id: string, call?: CallOptions): Promise<Browser> {
    return this.#get(at(BROWSERS, id), undefined, call);
  }

  listBrowsers(page?: Paged, call?: CallOptions): Promise<List<Browser>> {
    return this.#get(BROWSERS, page, call);
  }

  act(id: string, actions: BrowserAction[] = [], call?: CallOptions): Promise<BrowserPage> {
    const body = JSON.stringify({ actions });
    return this.#send({
      method: "POST",
      path: `${at(BROWSERS, id)}/act`,
      body,
      acts: true,
      ...call,
    });
  }

  stopBrowser(id: string, call?: CallOptions): Promise<Browser> {
    return this.request("DELETE", at(BROWSERS, id), undefined, call);
  }

  createMonitor(options: MonitorOptions, call?: CallOptions): Promise<Monitor> {
    return this.request("POST", MONITORS, options, call);
  }

  getMonitor(id: string, call?: CallOptions): Promise<Monitor> {
    return this.#get(at(MONITORS, id), undefined, call);
  }

  listMonitors(page?: Paged, call?: CallOptions): Promise<List<Monitor>> {
    return this.#get(MONITORS, page, call);
  }

  updateMonitor(id: string, changes: MonitorChanges, call?: CallOptions): Promise<Monitor> {
    return this.request("PATCH", at(MONITORS, id), changes, call);
  }

  deleteMonitor(id: string, call?: CallOptions): Promise<{ id: string; status: "deleted" }> {
    return this.request("DELETE", at(MONITORS, id), undefined, call);
  }

  usage(options?: UsageOptions, call?: CallOptions): Promise<Usage> {
    return this.#get("/v1/usage", options, call);
  }

  receipt(id: string, call?: CallOptions): Promise<Receipt> {
    return this.#get(at("/v1/usage", id), undefined, call);
  }

  request<Data extends object, Body extends object = object>(
    method: Method,
    path: string,
    body?: Body,
    call?: CallOptions,
  ): Promise<Data> {
    const request: Request = { method, path, ...call };
    if (body !== undefined) request.body = JSON.stringify(body);
    return this.#send(request);
  }

  #get<Data extends object>(
    path: string,
    query: Paged | UsageOptions = {},
    call?: CallOptions,
  ): Promise<Data> {
    const given = Object.entries(query).filter(([, value]) => value !== undefined);
    const search = new URLSearchParams(given).toString();
    return this.request("GET", search ? `${path}?${search}` : path, undefined, call);
  }

  async #wait(path: string, id: string, wait: WaitOptions = {}): Promise<Job> {
    const { signal, waitTimeoutMs = 900_000 } = wait;
    const deadline = Date.now() + waitTimeoutMs;
    const items: JobItem[] = [];
    let cursor: string | undefined;
    for (let pause = 1_000; ;) {
      const page = await this.#get<Job>(at(path, id), { cursor }, { signal }).catch((error) => {
        if (!(error instanceof StophyError)) throw error;
        throw new StophyError(error.message, { ...error, job_id: id, cause: error });
      });
      const { next_cursor, ...job } = page;
      items.push(...page.items);
      cursor = next_cursor ?? cursor;
      if (job.status === "queued" || job.status === "running") {
        if (Date.now() + pause > deadline) throw stillRunning(id, waitTimeoutMs);
        await sleep(pause, signal);
        pause = Math.min(pause + 1_000, 5_000);
      } else if (next_cursor === undefined) {
        return remember({ ...job, items }, replyOf(page));
      }
    }
  }
}

function at(path: string, id: string): string {
  return `${path}/${encodeURIComponent(id)}`;
}

function stillRunning(id: string, waitTimeoutMs: number): StophyError {
  const message = `${id} is still running after ${waitTimeoutMs / 1000} seconds. Wait for it again with its id, or cancel it.`;
  return new StophyError(message, { code: "wait_timeout", status: 0, job_id: id });
}
