from __future__ import annotations

from typing import Any, Callable, Literal, Mapping, Optional, TypeVar

from langchain_core.tools import ArgsSchema, BaseTool, BaseToolkit, ToolException
from langchain_core.tools.base import ToolExceptionHandlerOutput
from pydantic import BaseModel, Field, PrivateAttr, SecretStr
from stophy import Stophy, StophyError
from stophy.types import SearchOptions

Response = TypeVar("Response")

WebSearchTime = Literal["qdr:d", "qdr:w", "qdr:m", "qdr:y"]
RedditSearchSort = Literal["relevance", "hot", "top", "newest", "comments"]
RedditSearchTime = Literal["hour", "day", "week", "month", "year", "all"]
AmazonSearchSort = Literal[
    "relevance", "price_low", "price_high", "rating", "newest", "best_sellers"
]
LinkedInJobsPosted = Literal["day", "week", "month"]
ZillowSearchStatus = Literal["for_sale", "for_rent", "sold"]


class _ToolkitClient:
    def __init__(self, api_key: SecretStr | None) -> None:
        self.api_key = api_key
        self.client = Stophy(api_key.get_secret_value() if api_key else None)

    def __deepcopy__(self, _memo: dict[int, object]) -> _ToolkitClient:
        return self


class StophyTool(BaseTool):
    """Base for Stophy tools. Reads STOPHY_API_KEY when api_key is not set."""

    api_key: Optional[SecretStr] = None
    handle_tool_error: bool | str | Callable[[ToolException], ToolExceptionHandlerOutput] | None = (
        True
    )

    _toolkit_client: _ToolkitClient | None = PrivateAttr(default=None)

    def __init__(self, *, _toolkit_client: _ToolkitClient | None = None, **kwargs: Any) -> None:
        super().__init__(**kwargs)
        self._toolkit_client = _toolkit_client

    def _call(self, endpoint: Callable[[Stophy], Response]) -> Response:
        try:
            if self._toolkit_client is not None and self.api_key == self._toolkit_client.api_key:
                return endpoint(self._toolkit_client.client)
            key = self.api_key.get_secret_value() if self.api_key else None
            with Stophy(key) as stophy:
                return endpoint(stophy)
        except StophyError as error:
            raise ToolException(str(error)) from error

    def _tool(self, provider: str, capability: str, **options: Any) -> Any:
        given = {name: value for name, value in options.items() if value is not None}
        return self._call(lambda stophy: stophy.tool(provider, capability, **given))


class WebSearchInput(BaseModel):
    query: str = Field(min_length=1, max_length=400, description="What to search for.")
    limit: Optional[int] = Field(default=None, ge=1, le=100, description="Most results to return.")
    tbs: Optional[WebSearchTime] = Field(
        default=None,
        description="Only pages from the past day, week, month or year. Leave out for any time.",
    )
    include_domains: Optional[list[str]] = Field(
        default=None, max_length=50, description="Only pages from these sites, such as reddit.com."
    )


class StophyWebSearch(StophyTool):
    """Search the web with Stophy."""

    name: str = "stophy_web_search"
    description: str = (
        "Search the web. Returns ranked pages with title, url and description. "
        "Use stophy_read_page to get the full text of one."
    )
    args_schema: Optional[ArgsSchema] = WebSearchInput

    def _run(
        self,
        query: str,
        limit: Optional[int] = None,
        tbs: Optional[WebSearchTime] = None,
        include_domains: Optional[list[str]] = None,
    ):
        options = SearchOptions()
        if limit is not None:
            options["limit"] = limit
        if tbs is not None:
            options["tbs"] = tbs
        if include_domains is not None:
            options["include_domains"] = include_domains
        return self._call(lambda stophy: stophy.search(query, **options))


class ReadPageInput(BaseModel):
    url: str = Field(description="The page to read, such as https://bun.com/docs.")
    max_chars: int = Field(default=40_000, ge=1, description="Most characters to return.")
    start: int = Field(
        default=0,
        ge=0,
        description="Where to start in the text. Send next_start from the last part.",
    )


def _part(page: Mapping[str, Any], start: int, most: int) -> dict[str, Any]:
    whole = str(page.get("markdown", ""))
    if start == 0 and len(whole) <= most:
        return dict(page)
    end = min(start + most, len(whole))
    if end < len(whole):
        space = next((at for at in range(end - 1, start, -1) if whole[at].isspace()), None)
        end = end if space is None else space
    cut = {**page, "markdown": whole[start:end], "total_chars": len(whole)}
    return {**cut, "next_start": end} if end < len(whole) else cut


class StophyReadPage(StophyTool):
    """Read a web page as markdown with Stophy."""

    name: str = "stophy_read_page"
    description: str = (
        "Read a web page and return its text as markdown. "
        "A long page comes in parts: when there is a next_start, send it as start "
        "to get the next part. Each part is a new paid read."
    )
    args_schema: Optional[ArgsSchema] = ReadPageInput

    def _run(self, url: str, max_chars: int = 40_000, start: int = 0):
        return _part(self._call(lambda stophy: stophy.scrape(url)), start, max_chars)


class RedditSearchInput(BaseModel):
    query: str = Field(min_length=1, description="Words to find.")
    subreddit: Optional[str] = Field(
        default=None, description="Only this subreddit, such as typescript."
    )
    sort: Optional[RedditSearchSort] = None
    time: Optional[RedditSearchTime] = None


class StophyRedditSearch(StophyTool):
    """Search Reddit posts with Stophy."""

    name: str = "stophy_reddit_search"
    description: str = (
        "Search Reddit posts to read what people say about a product, place or topic. "
        "Returns posts with title, url, score and comment count."
    )
    args_schema: Optional[ArgsSchema] = RedditSearchInput

    def _run(
        self,
        query: str,
        subreddit: Optional[str] = None,
        sort: Optional[RedditSearchSort] = None,
        time: Optional[RedditSearchTime] = None,
    ):
        return self._tool(
            "reddit", "search", query=query, subreddit=subreddit, sort=sort, time=time
        )


class PlaceSearchInput(BaseModel):
    query: str = Field(min_length=1, description="What to find, such as coffee.")
    location: str = Field(min_length=1, description="Where, such as Austin, TX.")
    open_now: Optional[bool] = Field(default=None, description="Only places open right now.")


class StophyPlaceSearch(StophyTool):
    """Find places on Google Maps with Stophy."""

    name: str = "stophy_place_search"
    description: str = (
        "Find places on Google Maps, such as restaurants, shops or clinics near a location. "
        "Returns name, address, rating, review count and hours."
    )
    args_schema: Optional[ArgsSchema] = PlaceSearchInput

    def _run(self, query: str, location: str, open_now: Optional[bool] = None):
        return self._tool(
            "google_maps", "search", query=query, location=location, open_now=open_now
        )


class ProductSearchInput(BaseModel):
    query: str = Field(min_length=1, description="What to buy, such as wireless earbuds.")
    max_price: Optional[float] = Field(
        default=None, gt=0, description="Highest price in the store's currency."
    )
    sort: Optional[AmazonSearchSort] = None


class StophyProductSearch(StophyTool):
    """Search Amazon products with Stophy."""

    name: str = "stophy_product_search"
    description: str = "Search Amazon products. Returns title, price, rating, review count and url."
    args_schema: Optional[ArgsSchema] = ProductSearchInput

    def _run(
        self,
        query: str,
        max_price: Optional[float] = None,
        sort: Optional[AmazonSearchSort] = None,
    ):
        return self._tool("amazon", "search", query=query, max_price=max_price, sort=sort)


class JobSearchInput(BaseModel):
    query: str = Field(min_length=1, description="Role or skill, such as data analyst.")
    location: Optional[str] = Field(default=None, description="City, region or country.")
    posted: Optional[LinkedInJobsPosted] = Field(default=None, description="Only jobs this new.")


class StophyJobSearch(StophyTool):
    """Search LinkedIn jobs with Stophy."""

    name: str = "stophy_job_search"
    description: str = (
        "Search public job posts on LinkedIn. "
        "Returns title, company, location, salary when shown and link."
    )
    args_schema: Optional[ArgsSchema] = JobSearchInput

    def _run(
        self,
        query: str,
        location: Optional[str] = None,
        posted: Optional[LinkedInJobsPosted] = None,
    ):
        return self._tool("linkedin", "jobs", query=query, location=location, posted=posted)


class HomeSearchInput(BaseModel):
    location: str = Field(
        min_length=1, description="City, ZIP code or neighborhood, such as Austin, TX."
    )
    status: Optional[ZillowSearchStatus] = None
    min_price: Optional[int] = Field(default=None, ge=0, description="Lowest price in US dollars.")
    max_price: Optional[int] = Field(default=None, ge=0, description="Highest price in US dollars.")
    min_bedrooms: Optional[int] = Field(default=None, ge=0)


class StophyHomeSearch(StophyTool):
    """Search US homes on Zillow with Stophy."""

    name: str = "stophy_home_search"
    description: str = (
        "Search US homes for sale or rent on Zillow. "
        "Returns address, price, beds, baths, size and url."
    )
    args_schema: Optional[ArgsSchema] = HomeSearchInput

    def _run(
        self,
        location: str,
        status: Optional[ZillowSearchStatus] = None,
        min_price: Optional[int] = None,
        max_price: Optional[int] = None,
        min_bedrooms: Optional[int] = None,
    ):
        return self._tool(
            "zillow",
            "search",
            location=location,
            status=status,
            min_price=min_price,
            max_price=max_price,
            min_bedrooms=min_bedrooms,
        )


class StophyToolkit(BaseToolkit):
    """Tools sharing a client. Use a with block or call close() when finished."""

    api_key: Optional[SecretStr] = None
    _connection: _ToolkitClient = PrivateAttr()

    def model_post_init(self, __context: object) -> None:
        self._connection = _ToolkitClient(self.api_key)

    def close(self) -> None:
        self._connection.client.close()

    def __enter__(self) -> StophyToolkit:
        return self

    def __exit__(self, *exc: object) -> None:
        self.close()

    def get_tools(self) -> list[BaseTool]:
        def bind(tool: type[StophyTool]) -> BaseTool:
            return tool(api_key=self.api_key, _toolkit_client=self._connection)

        return [
            bind(tool)
            for tool in (
                StophyWebSearch,
                StophyReadPage,
                StophyRedditSearch,
                StophyPlaceSearch,
                StophyProductSearch,
                StophyJobSearch,
                StophyHomeSearch,
            )
        ]
