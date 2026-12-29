from __future__ import annotations

from typing import Any, Dict, List, Literal, Optional, Union

from typing_extensions import NotRequired, Required, TypedDict

Source = Literal["web", "news", "images", "tools"]
Every = Literal["15m", "1h", "6h", "1d", "7d"]
UsageBy = Literal["day", "key", "endpoint", "endpoint_day"]
ProxyLevel = Literal["auto", "standard", "premium"]


class Warning(TypedDict):
    code: str
    message: str
    source: NotRequired[Source]
    param: NotRequired[str]
    position: NotRequired[int]


class Reply(TypedDict):
    warnings: List[Warning]
    request_id: NotRequired[str]
    cost_usd: NotRequired[float]


class Problem(TypedDict):
    code: str
    message: str


class Location(TypedDict, total=False):
    country: str
    languages: List[str]


class Viewport(TypedDict):
    width: int
    height: int


class JsonFormat(TypedDict):
    type: Literal["json"]
    prompt: NotRequired[str]
    schema: NotRequired[Dict[str, Any]]


class QuestionFormat(TypedDict):
    type: Literal["question"]
    question: str


class HighlightsFormat(TypedDict):
    type: Literal["highlights"]
    query: str


class ScreenshotFormat(TypedDict):
    type: Literal["screenshot"]
    full_page: NotRequired[bool]
    viewport: NotRequired[Viewport]


TextFormat = Union[
    Literal["markdown", "html", "raw_html", "links", "images", "summary"],
    JsonFormat,
    QuestionFormat,
    HighlightsFormat,
]
Format = Union[TextFormat, Literal["screenshot", "branding"], ScreenshotFormat]


class WaitStep(TypedDict):
    type: Literal["wait"]
    milliseconds: NotRequired[int]
    selector: NotRequired[str]


class ClickStep(TypedDict):
    type: Literal["click"]
    selector: str


class WriteStep(TypedDict):
    type: Literal["write"]
    text: str
    selector: NotRequired[str]


class PressStep(TypedDict):
    type: Literal["press"]
    key: str


class ScrollStep(TypedDict):
    type: Literal["scroll"]
    direction: NotRequired[Literal["down", "up"]]
    amount: NotRequired[int]


class ScreenshotStep(TypedDict):
    type: Literal["screenshot"]
    full_page: NotRequired[bool]


PageStep = Union[WaitStep, ClickStep, WriteStep, PressStep, ScrollStep]
Action = Union[PageStep, ScreenshotStep]


class _ReadOptions(TypedDict, total=False):
    only_main_content: bool
    include_tags: List[str]
    exclude_tags: List[str]
    location: Location
    max_age: int
    timeout: int
    wait_for: Union[int, str]
    mobile: bool


class PageOptions(_ReadOptions, total=False):
    formats: List[Format]
    proxy: ProxyLevel
    headers: Dict[str, str]
    actions: List[Action]


class ScrapeOptions(PageOptions, total=False):
    zero_data_retention: bool


class Link(TypedDict):
    url: str
    text: NotRequired[str]


class PageImage(TypedDict):
    url: str
    alt: NotRequired[str]


class Links(TypedDict):
    internal: List[Link]
    external: List[Link]


class Metadata(TypedDict, total=False):
    title: str
    description: str
    language: str
    author: str
    published_time: str
    modified_time: str
    site_name: str
    type: str
    image: str
    favicon: str
    keywords: List[str]
    url: Required[str]
    source_url: Required[str]
    canonical_url: str
    status_code: Required[int]
    content_type: str
    proxy_used: Required[ProxyLevel]
    cached_at: str


class Screenshots(TypedDict):
    screenshots: List[str]


class Page(TypedDict, total=False):
    markdown: str
    html: str
    raw_html: str
    summary: str
    answer: str
    highlights: str
    json: Any
    links: Links
    images: List[PageImage]
    screenshot: str
    actions: Screenshots
    branding: Dict[str, Any]
    metadata: Required[Metadata]


class SearchPageOptions(_ReadOptions, total=False):
    limit: int
    formats: List[TextFormat]
    proxy: ProxyLevel
    actions: List[PageStep]


class SearchOptions(TypedDict, total=False):
    sources: List[Source]
    limit: int
    country: str
    lang: str
    location: str
    safe: bool
    tbs: str
    include_domains: List[str]
    exclude_domains: List[str]
    timeout: int
    max_age: int
    zero_data_retention: bool
    scrape_options: SearchPageOptions


class WebResult(TypedDict):
    url: str
    title: str
    position: int
    description: NotRequired[str]
    date: NotRequired[str]
    page: NotRequired[Page]


class NewsResult(WebResult):
    publisher: NotRequired[str]
    image: NotRequired[str]


class ImageResult(TypedDict):
    url: str
    image: str
    position: int
    title: NotRequired[str]
    width: NotRequired[int]
    height: NotRequired[int]
    thumbnail: NotRequired[str]


class Tool(TypedDict):
    provider: str
    capability: str
    description: str
    options: Dict[str, str]
    price_usd: float


class SearchResults(TypedDict, total=False):
    web: List[WebResult]
    news: List[NewsResult]
    images: List[ImageResult]
    tools: List[Tool]


class MapOptions(TypedDict, total=False):
    limit: int
    search: str
    include_paths: List[str]
    exclude_paths: List[str]
    include_subdomains: bool
    sitemap: Literal["include", "only", "skip"]
    location: Location
    zero_data_retention: bool


class MapLink(TypedDict):
    url: str
    title: NotRequired[str]
    description: NotRequired[str]
    lastmod: NotRequired[str]


class SiteMap(TypedDict):
    links: List[MapLink]


class Webhook(TypedDict):
    url: str
    metadata: NotRequired[Any]
    headers: NotRequired[Dict[str, str]]


class JobWebhook(Webhook):
    events: NotRequired[List[Literal["started", "page", "completed", "failed"]]]


class CrawlPageOptions(_ReadOptions, total=False):
    formats: List[Format]
    proxy: Literal["standard"]
    headers: Dict[str, str]
    actions: List[Action]


class CrawlPlan(TypedDict, total=False):
    limit: int
    max_discovery_depth: int
    include_paths: List[str]
    exclude_paths: List[str]
    allow_subdomains: bool
    allow_external_links: bool


class PrivateCrawlOptions(CrawlPlan, total=False):
    urls: List[str]
    sitemap: Literal["include", "skip"]
    scrape_options: CrawlPageOptions


class CrawlOptions(PrivateCrawlOptions, total=False):
    prompt: str
    webhook: JobWebhook


class BatchScrapeOptions(PageOptions, total=False):
    webhook: JobWebhook


class StartedJob(TypedDict):
    id: str
    status: Literal["queued"]
    generated_options: NotRequired[CrawlPlan]


class ReadItem(Page):
    index: int
    url: NotRequired[str]


class FailedItem(TypedDict):
    index: int
    url: NotRequired[str]
    error: Problem


JobItem = Union[ReadItem, FailedItem]


class Job(TypedDict):
    id: str
    status: Literal["queued", "running", "completed", "failed", "cancelled"]
    total: int
    completed: int
    failed: int
    total_cost_usd: float
    created_at: str
    items: List[JobItem]
    next_cursor: NotRequired[str]
    completed_at: NotRequired[str]
    expires_at: NotRequired[str]
    error: NotRequired[Problem]
    webhook_error: NotRequired[str]


class CancelledJob(TypedDict):
    id: str
    status: Literal["cancelled"]
    total_cost_usd: float


class CrawledPage(Page):
    url: str


class MissedPage(TypedDict):
    url: str
    error: Problem


class PrivateCrawl(TypedDict):
    status: Literal["completed", "partial"]
    items: List[CrawledPage]
    failed: List[MissedPage]
    remaining: List[str]


class ParseOptions(TypedDict, total=False):
    pages: str
    formats: List[
        Union[Literal["markdown", "html", "links", "images", "pages", "summary"], JsonFormat]
    ]
    ocr: Literal["auto", "off", "force"]
    zero_data_retention: bool


class ParsedPage(TypedDict):
    number: int
    markdown: str
    html: NotRequired[str]
    ocr: NotRequired[bool]


class FileMetadata(TypedDict):
    content_type: str
    num_pages: int
    total_pages: int
    truncated: bool
    title: NotRequired[str]
    description: NotRequired[str]
    author: NotRequired[str]
    language: NotRequired[str]
    published_time: NotRequired[str]
    modified_time: NotRequired[str]
    source_url: NotRequired[str]
    file_name: NotRequired[str]


class ParsedFile(TypedDict, total=False):
    markdown: str
    html: str
    links: List[Link]
    images: List[PageImage]
    summary: str
    json: Any
    pages: List[ParsedPage]
    metadata: Required[FileMetadata]


class BrowserOptions(TypedDict, total=False):
    profile_id: str
    proxy: Literal["residential", "none"]
    proxy_limit_mb: int
    country: str
    solve_captchas: bool
    timeout: int
    viewport: Viewport
    zero_data_retention: bool


class Browser(TypedDict):
    id: str
    status: Literal["starting", "running", "stopping", "stopped", "failed"]
    profile_id: NotRequired[str]
    created_at: str
    expires_at: NotRequired[str]
    duration_ms: int
    proxy_bytes: int
    direct_bytes: int
    total_cost_usd: float


class OpenBrowser(Browser):
    cdp_url: str
    live_url: str
    takeover_url: str


class BrowserList(TypedDict):
    items: List[Browser]
    next_cursor: NotRequired[str]


class GotoAction(TypedDict):
    type: Literal["goto"]
    url: str


class BackAction(TypedDict):
    type: Literal["back"]


class ClickAction(TypedDict):
    type: Literal["click"]
    ref: NotRequired[int]
    selector: NotRequired[str]


class WriteAction(TypedDict):
    type: Literal["write"]
    text: str
    ref: NotRequired[int]
    selector: NotRequired[str]


class SelectAction(TypedDict):
    type: Literal["select"]
    option: str
    ref: NotRequired[int]
    selector: NotRequired[str]


class ScreenshotAction(TypedDict):
    type: Literal["screenshot"]


class TabAction(TypedDict):
    type: Literal["tab"]
    number: int


BrowserAction = Union[
    GotoAction,
    BackAction,
    ClickAction,
    WriteAction,
    SelectAction,
    PressStep,
    ScrollStep,
    WaitStep,
    ScreenshotAction,
    TabAction,
]


class Tab(TypedDict):
    title: str
    url: str
    open: bool


class FailedAction(TypedDict):
    action: int
    message: str


class BrowserPage(TypedDict):
    url: str
    title: str
    content: str
    more_above: bool
    more_below: bool
    tabs: NotRequired[List[Tab]]
    dialogs: NotRequired[List[str]]
    screenshots: NotRequired[List[str]]
    failed: NotRequired[FailedAction]


class Alert(TypedDict, total=False):
    field: str
    below: float
    above: float
    new: bool


class MonitorOptions(TypedDict, total=False):
    run: Required[Dict[str, Any]]
    every: Required[Every]
    webhook: Required[Webhook]
    name: str
    alert: Alert


class MonitorChanges(TypedDict, total=False):
    name: Optional[str]
    every: Every
    alert: Optional[Alert]
    webhook: Webhook
    paused: bool


class LastCheck(TypedDict):
    status: Literal["first", "same", "alerted", "failed"]
    checked_at: str
    value: NotRequired[Any]
    error: NotRequired[Problem]


class Monitor(TypedDict):
    id: str
    name: Optional[str]
    status: Literal["active", "paused", "stopped"]
    run: Dict[str, Any]
    every: Every
    alert: Optional[Alert]
    webhook: Webhook
    monthly_cost_usd: float
    last_check: Optional[LastCheck]
    next_check_at: Optional[str]
    created_at: str
    webhook_error: NotRequired[str]


class MonitorList(TypedDict):
    items: List[Monitor]
    next_cursor: NotRequired[str]


class DeletedMonitor(TypedDict):
    id: str
    status: Literal["deleted"]


class Spent(TypedDict):
    requests: int
    cost_usd: float
    period: NotRequired[str]
    key_id: NotRequired[Optional[str]]
    endpoint: NotRequired[Optional[str]]


Usage = TypedDict("Usage", {"balance_usd": float, "from": str, "to": str, "usage": List[Spent]})


class Receipt(TypedDict):
    billing_id: str
    state: str
    charged_micros: int
    cost_usd: float
    finished_at: Optional[str]


class JobEvent(TypedDict):
    type: Literal["job.started", "job.page", "job.completed", "job.failed"]
    event_id: str
    id: str
    kind: Literal["crawl", "batch"]
    data: List[JobItem]
    metadata: Any


class MonitorEvent(TypedDict):
    type: Literal["monitor.alert", "monitor.stopped"]
    event_id: str
    monitor_id: str
    name: Optional[str]
    checked_at: str
    metadata: Any
    url: NotRequired[str]
    changes: NotRequired[Any]
    data: NotRequired[Any]
    new_items: NotRequired[List[Any]]
    error: NotRequired[Problem]


WebhookEvent = Union[JobEvent, MonitorEvent]
