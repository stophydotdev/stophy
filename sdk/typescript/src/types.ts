export type Json = string | number | boolean | null | Json[] | JsonObject;

export interface JsonObject {
  [name: string]: Json | undefined;
}

export interface Warning {
  code: string;
  message: string;
  source?: Source;
  param?: string;
  position?: number;
}

export interface Reply {
  request_id?: string;
  cost_usd?: number;
  warnings: Warning[];
}

export interface Problem {
  code: string;
  message: string;
}

export interface Paged {
  cursor?: string;
}

export interface List<Item> {
  items: Item[];
  next_cursor?: string;
}

export interface Location {
  country?: string;
  languages?: string[];
}

export interface Viewport {
  width: number;
  height: number;
}

interface JsonFormat {
  type: "json";
  prompt?: string;
  schema?: JsonObject;
}

type TextFormat =
  | "markdown"
  | "html"
  | "raw_html"
  | "links"
  | "images"
  | "summary"
  | JsonFormat
  | { type: "question"; question: string }
  | { type: "highlights"; query: string };

export type Format =
  | TextFormat
  | "branding"
  | "screenshot"
  | { type: "screenshot"; full_page?: boolean; viewport?: Viewport };

type Wait =
  | { type: "wait"; milliseconds: number; selector?: undefined }
  | { type: "wait"; selector: string; milliseconds?: undefined };

type PageStep =
  | Wait
  | { type: "click"; selector: string }
  | { type: "write"; text: string; selector?: string }
  | { type: "press"; key: string }
  | { type: "scroll"; direction?: "down" | "up"; amount?: number };

export type Action = PageStep | { type: "screenshot"; full_page?: boolean };

export interface PageOptions {
  formats?: Format[];
  only_main_content?: boolean;
  include_tags?: string[];
  exclude_tags?: string[];
  location?: Location;
  proxy?: "auto" | "standard" | "premium";
  headers?: Record<string, string>;
  max_age?: number;
  timeout?: number;
  wait_for?: number | string;
  mobile?: boolean;
  actions?: Action[];
}

export interface ScrapeOptions extends PageOptions {
  zero_data_retention?: boolean;
}

export interface Link {
  url: string;
  text?: string;
}

export interface PageImage {
  url: string;
  alt?: string;
}

export interface Metadata {
  title?: string;
  description?: string;
  language?: string;
  author?: string;
  published_time?: string;
  modified_time?: string;
  site_name?: string;
  type?: string;
  image?: string;
  favicon?: string;
  keywords?: string[];
  url: string;
  source_url: string;
  canonical_url?: string;
  status_code: number;
  content_type?: string;
  proxy_used: "auto" | "standard" | "premium";
  cached_at?: string;
}

interface TypeStyle {
  font?: string;
  size?: string;
  weight?: string;
}

export interface Branding {
  color_scheme?: "light" | "dark";
  logo?: string;
  favicon?: string;
  social_image?: string;
  colors: {
    primary?: string;
    accent?: string;
    background?: string;
    text?: string;
    link?: string;
  };
  fonts: string[];
  typography: { body?: TypeStyle; heading?: TypeStyle };
  button?: { background?: string; text?: string; border_radius?: string };
}

export interface Page {
  markdown?: string;
  html?: string;
  raw_html?: string;
  summary?: string;
  answer?: string;
  highlights?: string;
  json?: Json;
  links?: { internal: Link[]; external: Link[] };
  images?: PageImage[];
  screenshot?: string;
  actions?: { screenshots: string[] };
  branding?: Branding;
  metadata: Metadata;
}

export type Source = "web" | "news" | "images" | "tools";

export interface SearchPageOptions extends Omit<PageOptions, "formats" | "headers" | "actions"> {
  limit?: number;
  formats?: TextFormat[];
  actions?: PageStep[];
}

export interface SearchOptions {
  sources?: Source[];
  limit?: number;
  country?: string;
  lang?: string;
  location?: string;
  safe?: boolean;
  tbs?: string;
  include_domains?: string[];
  exclude_domains?: string[];
  timeout?: number;
  max_age?: number;
  zero_data_retention?: boolean;
  scrape_options?: SearchPageOptions;
}

export interface WebResult {
  url: string;
  title: string;
  position: number;
  description?: string;
  date?: string;
  page?: Page;
}

export interface NewsResult extends WebResult {
  publisher?: string;
  image?: string;
}

export interface ImageResult {
  url: string;
  image: string;
  position: number;
  title?: string;
  width?: number;
  height?: number;
  thumbnail?: string;
}

export interface Tool {
  provider: string;
  capability: string;
  description: string;
  options: Record<string, string>;
  price_usd: number;
}

export interface SearchResults {
  web?: WebResult[];
  news?: NewsResult[];
  images?: ImageResult[];
  tools?: Tool[];
}

export interface ToolCall {
  provider: string;
  capability: string;
  options?: JsonObject;
}

export interface ToolSettings {
  max_age?: number;
  zero_data_retention?: boolean;
}

export interface ToolData extends JsonObject {
  items?: JsonObject[];
  next_cursor?: string;
}

export interface MapOptions {
  limit?: number;
  search?: string;
  include_paths?: string[];
  exclude_paths?: string[];
  include_subdomains?: boolean;
  sitemap?: "include" | "only" | "skip";
  location?: Location;
  zero_data_retention?: boolean;
}

export interface SiteMap {
  links: { url: string; title?: string; description?: string; lastmod?: string }[];
}

export interface Webhook {
  url: string;
  metadata?: Json;
  headers?: Record<string, string>;
}

export interface JobWebhook extends Webhook {
  events?: ("started" | "page" | "completed" | "failed")[];
}

interface CrawlPlan {
  limit?: number;
  max_discovery_depth?: number;
  include_paths?: string[];
  exclude_paths?: string[];
  allow_subdomains?: boolean;
  allow_external_links?: boolean;
}

export interface CrawlOptions extends CrawlPlan {
  urls?: string[];
  prompt?: string;
  sitemap?: "include" | "skip";
  scrape_options?: Omit<PageOptions, "proxy"> & { proxy?: "standard" };
  webhook?: JobWebhook;
}

export interface PrivateCrawlOptions extends Omit<CrawlOptions, "prompt" | "webhook"> {
  zero_data_retention: true;
}

export interface PrivateCrawl {
  status: "completed" | "partial";
  items: (Page & { url: string })[];
  failed: { url: string; error: Problem }[];
  remaining: string[];
}

export interface BatchScrapeOptions extends PageOptions {
  webhook?: JobWebhook;
}

export interface StartedJob {
  id: string;
  status: "queued";
  generated_options?: CrawlPlan;
}

export type JobItem =
  | ({ index: number; url?: string; error?: undefined } & Page)
  | { index: number; url?: string; error: Problem };

export interface Job extends List<JobItem> {
  id: string;
  status: "queued" | "running" | "completed" | "failed" | "cancelled";
  total: number;
  completed: number;
  failed: number;
  total_cost_usd: number;
  created_at: string;
  completed_at?: string;
  expires_at?: string;
  error?: Problem;
  webhook_error?: string;
}

export interface CancelledJob {
  id: string;
  status: "cancelled";
  total_cost_usd: number;
}

export interface ParseOptions {
  pages?: string;
  formats?: ("markdown" | "html" | "links" | "images" | "pages" | "summary" | JsonFormat)[];
  ocr?: "auto" | "off" | "force";
  zero_data_retention?: boolean;
}

export interface ParsedFile {
  markdown?: string;
  html?: string;
  links?: Link[];
  images?: PageImage[];
  summary?: string;
  json?: Json;
  pages?: { number: number; markdown: string; html?: string; ocr?: boolean }[];
  metadata: {
    title?: string;
    description?: string;
    author?: string;
    language?: string;
    published_time?: string;
    modified_time?: string;
    source_url?: string;
    file_name?: string;
    content_type: string;
    num_pages: number;
    total_pages: number;
    truncated: boolean;
  };
}

export interface BrowserOptions {
  profile_id?: string;
  proxy?: "residential" | "none";
  proxy_limit_mb?: number;
  country?: string;
  solve_captchas?: boolean;
  timeout?: number;
  viewport?: Viewport;
  zero_data_retention?: boolean;
}

export interface Browser {
  id: string;
  status: "starting" | "running" | "stopping" | "stopped" | "failed";
  profile_id?: string;
  created_at: string;
  expires_at?: string;
  duration_ms: number;
  proxy_bytes: number;
  direct_bytes: number;
  total_cost_usd: number;
}

export interface OpenBrowser extends Browser {
  cdp_url: string;
  live_url: string;
  takeover_url: string;
}

type Target = { ref: number; selector?: undefined } | { selector: string; ref?: undefined };

export type BrowserAction =
  | Wait
  | { type: "goto"; url: string }
  | { type: "back" }
  | ({ type: "click" } & Target)
  | ({ type: "write"; text: string } & (Target | { ref?: undefined; selector?: undefined }))
  | ({ type: "select"; option: string } & Target)
  | { type: "press"; key: string }
  | { type: "scroll"; direction?: "down" | "up"; amount?: number }
  | { type: "screenshot" }
  | { type: "tab"; number: number };

export interface BrowserPage {
  url: string;
  title: string;
  content: string;
  more_above: boolean;
  more_below: boolean;
  tabs?: { title: string; url: string; open: boolean }[];
  dialogs?: string[];
  screenshots?: string[];
  failed?: { action: number; message: string };
}

type WithoutAge<Options> = Omit<Options, "max_age">;

export type MonitorRun =
  | ({ url: string } & WithoutAge<ScrapeOptions>)
  | ({ tool: ToolCall } & WithoutAge<ToolSettings>)
  | ({ query: string } & WithoutAge<SearchOptions>);

export type Alert =
  | { field: string; below?: number; above?: undefined; new?: undefined }
  | { field: string; above: number; below?: undefined; new?: undefined }
  | { new: true; field?: undefined; below?: undefined; above?: undefined };

export type Every = "15m" | "1h" | "6h" | "1d" | "7d";

export interface MonitorOptions {
  run: MonitorRun;
  every: Every;
  webhook: Webhook;
  name?: string;
  alert?: Alert;
}

export interface MonitorChanges {
  name?: string | null;
  every?: Every;
  alert?: Alert | null;
  webhook?: Webhook;
  paused?: boolean;
}

export interface Monitor {
  id: string;
  name: string | null;
  status: "active" | "paused" | "stopped";
  run: MonitorRun;
  every: Every;
  alert: Alert | null;
  webhook: { url: string };
  monthly_cost_usd: number;
  last_check: {
    status: "first" | "same" | "alerted" | "failed";
    checked_at: string;
    value?: Json;
    error?: Problem;
  } | null;
  next_check_at: string | null;
  created_at: string;
  webhook_error?: string;
}

export interface UsageOptions {
  from?: string;
  to?: string;
  by?: "day" | "key" | "endpoint" | "endpoint_day";
}

export interface Usage {
  balance_usd: number;
  from: string;
  to: string;
  usage: {
    requests: number;
    cost_usd: number;
    period?: string;
    key_id?: string | null;
    endpoint?: string | null;
  }[];
}

export interface Receipt {
  billing_id: string;
  state: string;
  charged_micros: number;
  cost_usd: number;
  finished_at: string | null;
}

export interface JobEvent {
  type: "job.started" | "job.page" | "job.completed" | "job.failed";
  event_id: string;
  id: string;
  kind: "crawl" | "batch";
  data: JobItem[];
  metadata: Json;
}

export interface MonitorEvent {
  type: "monitor.alert" | "monitor.stopped";
  event_id: string;
  monitor_id: string;
  name: string | null;
  checked_at: string;
  metadata: Json;
  url?: string;
  changes?: Json;
  data?: Json;
  new_items?: Json[];
  error?: Problem;
}

export type WebhookEvent = JobEvent | MonitorEvent;
