pub const COMMAND: &str = "{before-help}{usage-heading} {usage}\n\n{all-args}{after-help}";

pub const SEARCH: &str = "\
Search the web, news and images. Use it when you have no link.
For an exact price, version or quote, read the page with `stophy scrape`.
For videos, products, places, jobs or social posts, try `stophy tool` first.";

pub const SEARCH_EXAMPLES: &str = "Examples:
  stophy search \"stripe api changelog\" --limit 5
  stophy search nvidia --sources news --tbs qdr:d
  stophy search \"rust async book\" --read";

pub const SCRAPE: &str = "\
Read one page as markdown. Use it when you have the link.
It can also take a screenshot, answer a question or pull out the fields you name.
For many pages use `stophy crawl`. For a PDF or Office file use `stophy parse`.";

pub const SCRAPE_EXAMPLES: &str = "Examples:
  stophy scrape https://example.com/pricing
  stophy scrape https://example.com/pricing --question \"What does the team plan cost?\"
  stophy scrape https://example.com --formats screenshot -o page.png";

pub const TOOL: &str = "\
Get data from one site, like a video's transcript, a product's price or a place's reviews.
Name a site to see its tools, options and prices for free. Then run one.";

pub const TOOL_EXAMPLES: &str = "Examples:
  stophy tool youtube
  stophy tool youtube transcript --video https://youtu.be/dQw4w9WgXcQ
  stophy tool reddit search --query rust --sort top";

pub const MAP: &str = "\
List a site's links without reading the pages.
Use it when you know the site but not the page. Then read the page with `stophy scrape`.";

pub const MAP_EXAMPLES: &str = "Examples:
  stophy map https://docs.stripe.com --search webhooks
  stophy map https://example.com --include-paths /blog/ --limit 50";

pub const CRAWL: &str = "\
Read many pages of one site, like its docs or blog. It finds the pages itself.
You pay for each page, so set --limit. It waits until the crawl is done.";

pub const CRAWL_EXAMPLES: &str = "Examples:
  stophy crawl https://docs.stripe.com --include-paths /webhooks --limit 20
  stophy crawl https://example.com --no-wait
  stophy crawl crawl_123
  stophy crawl crawl_123 --cancel";

pub const PARSE: &str = "\
Read a PDF, Word, Excel or PowerPoint file, from your computer or a link.
It reads scanned pages too.";

pub const PARSE_EXAMPLES: &str = "Examples:
  stophy parse report.pdf --pages 1-5
  stophy parse https://example.com/report.pdf --formats summary";

pub const BROWSER: &str = "\
Open a real browser and keep it open. Use it for a login, a form or a task across several pages.
It costs money while it is open, so close it when you finish.
To read one page, use `stophy scrape`.";

pub const BROWSER_EXAMPLES: &str = "Examples:
  stophy browser open https://example.com/contact
  stophy browser act br_123 \"write 2 hello\" \"click 3\"
  stophy browser close br_123";

pub const MONITOR: &str = "\
Check a page, a search or a site tool on a schedule, and call your webhook when it changes.
Each check costs the same as running it once.";

pub const MONITOR_EXAMPLES: &str = "Examples:
  stophy monitor create https://example.com/pricing --every 1d --webhook https://example.com/hook
  stophy monitor list
  stophy monitor update mon_123 --pause
  stophy monitor delete mon_123";
