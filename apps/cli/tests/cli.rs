use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Command, Output, Stdio},
    sync::{Arc, Mutex, PoisonError},
    thread,
    time::Duration,
};

use anyhow::{Context, Result};
use serde_json::{Value, json};
use tempfile::TempDir;

type Reply = (u16, Value);

const NEVER: u16 = 0;

#[derive(Clone)]
struct Asked {
    line: String,
    key: String,
    body: String,
}

struct Fake {
    home: TempDir,
    origin: String,
    asked: Arc<Mutex<Vec<Asked>>>,
}

fn ok(data: Value) -> Reply {
    let answer = json!({ "success": true, "data": data, "cost_usd": 0.001, "request_id": "req_1" });
    (200, answer)
}

fn serve(stream: &TcpStream, reply: &Reply) -> Result<Asked> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let (mut size, mut key) = (0, String::new());
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        let Some((name, value)) = header.trim().split_once(": ") else {
            break;
        };
        match name.to_lowercase().as_str() {
            "content-length" => size = value.parse()?,
            "authorization" => value.clone_into(&mut key),
            _ => {}
        }
    }
    let mut body = vec![0; size];
    reader.read_exact(&mut body)?;
    let text = reply.1.to_string();
    if reply.0 != NEVER {
        write!(
            &mut &*stream,
            "HTTP/1.1 {} x\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{text}",
            reply.0,
            text.len()
        )?;
    }
    Ok(Asked {
        line: line.replace(" HTTP/1.1\r\n", ""),
        key,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

impl Fake {
    fn new(replies: Vec<Reply>) -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let origin = format!("http://{}", listener.local_addr()?);
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&asked);
        thread::spawn(move || {
            let mut open = Vec::new();
            for reply in replies {
                let Ok((stream, _)) = listener.accept() else {
                    return;
                };
                if let Ok(request) = serve(&stream, &reply) {
                    seen.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(request);
                }
                open.push(stream);
            }
        });
        Ok(Self {
            home: TempDir::new()?,
            origin,
            asked,
        })
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_stophy"));
        command
            .args(args)
            .current_dir(self.home.path())
            .env("HOME", self.home.path())
            .env("APPDATA", self.home.path())
            .env("STOPHY_BASE_URL", &self.origin)
            .env("STOPHY_API_KEY", "st_test_key")
            .env("NO_OPEN_BROWSER", "1");
        for name in [
            "XDG_CONFIG_HOME",
            "STOPHY_AGENT",
            "AI_AGENT",
            "CLAUDECODE",
            "CODEX_CI",
            "CURSOR_AGENT",
            "GEMINI_CLI",
        ] {
            command.env_remove(name);
        }
        command
    }

    fn run(&self, args: &[&str]) -> Result<Output> {
        Ok(self.command(args).output()?)
    }

    fn asked(&self) -> Vec<Asked> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn body(&self) -> Result<Value> {
        let asked = self.asked();
        let last = asked.last().context("nothing was sent")?;
        Ok(serde_json::from_str(&last.body)?)
    }

    fn saved(&self) -> Vec<PathBuf> {
        fs::read_dir(self.home.path().join(".stophy"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some())
            .collect()
    }
}

fn out(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn err(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn page(markdown: &str) -> Reply {
    ok(json!({
        "markdown": markdown,
        "metadata": { "title": "Example", "url": "https://example.com/", "status_code": 200 },
    }))
}

fn long() -> String {
    "one line of the page\n".repeat(1_000)
}

#[test]
fn a_short_page_prints_as_it_is_and_the_cost_goes_to_stderr() -> Result<()> {
    let fake = Fake::new(vec![page("# Hi\n\nTwo\nlines")])?;
    let done = fake.run(&[
        "scrape",
        "example.com",
        "--wait-for",
        "500",
        "--country",
        "de",
    ])?;
    assert_eq!(out(&done), "# Hi\n\nTwo\nlines\n");
    assert_eq!(err(&done), "[Example | https://example.com/ | $0.001]\n");
    assert_eq!(
        fake.body()?,
        json!({ "url": "https://example.com", "wait_for": 500, "location": { "country": "de" } })
    );
    assert_eq!(fake.asked()[0].key, "Bearer st_test_key");
    assert!(fake.saved().is_empty());
    Ok(())
}

#[test]
fn a_long_page_prints_whole_unless_the_caller_cuts_it() -> Result<()> {
    let fake = Fake::new(vec![
        page(&long()),
        page("One two three four"),
        page("One two three four"),
        page("One two three four"),
    ])?;
    assert_eq!(out(&fake.run(&["scrape", "example.com"])?), long());
    let done = fake.run(&["scrape", "example.com", "--max-chars", "9"])?;
    assert_eq!(out(&done), "One two\n");
    assert!(err(&done).contains("add --start 7"), "{}", err(&done));
    let done = fake.run(&["scrape", "example.com", "--start", "7"])?;
    assert_eq!(out(&done), " three four\n");
    let done = fake.run(&["scrape", "example.com", "--start", "99"])?;
    assert!(err(&done).contains("This has 18 characters."));
    let done = fake.run(&["scrape", "example.com", "--max-chars", "9", "--json"])?;
    assert!(err(&done).contains("Leave out --max-chars"));
    assert_eq!(fake.asked().len(), 4);
    assert!(fake.saved().is_empty());
    Ok(())
}

#[test]
fn a_page_goes_to_the_file_and_our_folder_stays_out_of_git() -> Result<()> {
    let fake = Fake::new(vec![page(&long()), page(&long())])?;
    let home = fake.home.path();
    fake.run(&["scrape", "example.com", "-o", "sub/page.md"])?;
    assert_eq!(fs::read_to_string(home.join("sub/page.md"))?, long());
    assert!(!home.join("sub/.gitignore").exists());
    fake.run(&["scrape", "example.com", "-o", ".stophy/page.md"])?;
    assert_eq!(fs::read_to_string(home.join(".stophy/page.md"))?, long());
    assert_eq!(fs::read_to_string(home.join(".stophy/.gitignore"))?, "*\n");
    Ok(())
}

#[test]
fn a_private_screenshot_needs_a_place_before_anything_is_sent() -> Result<()> {
    let shot = json!({ "screenshot": "data:image/png;base64,aGk=", "metadata": {} });
    let fake = Fake::new(vec![ok(shot)])?;
    let args = [
        "scrape",
        "a.com",
        "--formats",
        "screenshot",
        "--zero-data-retention",
    ];
    let done = fake.run(&args)?;
    assert!(err(&done).contains("Add -o page.png"));
    assert!(fake.asked().is_empty());
    fake.run(&[&args[..], &["-o", "shot.png"]].concat())?;
    assert_eq!(fs::read(fake.home.path().join("shot.png"))?, b"hi");
    Ok(())
}

#[test]
fn a_search_prints_every_result_whole() -> Result<()> {
    let hits: Vec<_> = (1..=10)
        .map(|at| {
            json!({
                "position": at,
                "title": format!("Result {at}"),
                "url": format!("https://example.com/{at}"),
                "description": "Some words here.\n\n".repeat(if at == 1 { 2 } else { 160 }),
            })
        })
        .collect();
    let fake = Fake::new(vec![ok(json!({ "web": hits }))])?;
    let done = fake.run(&[
        "search",
        "two",
        "words",
        "--read",
        "--include-domains",
        "a.com,b.com",
    ])?;
    let shown = out(&done);
    for at in 1..=10 {
        assert!(
            shown.contains(&format!(
                "## {at}. Result {at}\nhttps://example.com/{at}\n\nSome"
            )),
            "{at}"
        );
    }
    assert!(shown.chars().count() > 25_000);
    assert!(fake.saved().is_empty());
    assert_eq!(err(&done), "[10 results | $0.001]\n");
    assert_eq!(
        fake.body()?,
        json!({
            "query": "two words",
            "include_domains": ["a.com", "b.com"],
            "scrape_options": { "formats": ["markdown"] },
        })
    );
    Ok(())
}

#[test]
fn json_is_the_exact_answer_and_nothing_else() -> Result<()> {
    let reply = page(&long());
    let refusal = json!({
        "success": false,
        "error": { "code": "invalid_input", "message": "`limit` is not valid.", "param": "limit" },
        "cost_usd": 0,
        "request_id": "req_9",
    });
    let fake = Fake::new(vec![
        reply.clone(),
        (400, refusal.clone()),
        (400, refusal.clone()),
    ])?;
    let done = fake.run(&["scrape", "example.com", "--json"])?;
    assert_eq!(out(&done), format!("{}\n", reply.1));
    assert_eq!(err(&done), "");
    let done = fake.run(&["search", "x", "--json"])?;
    assert_eq!(out(&done), format!("{refusal}\n"));
    assert_eq!(done.status.code(), Some(1));
    let done = fake.run(&["search", "x"])?;
    assert_eq!(out(&done), "");
    assert_eq!(
        err(&done),
        "Error: `limit` is not valid. (invalid_input)\n\
         Next: Add --help to the command to see its options.\nRequest id: req_9\n"
    );
    Ok(())
}

#[test]
fn a_tool_sends_its_options_and_fixes_a_number_that_should_be_text() -> Result<()> {
    let refusal = json!({
        "success": false,
        "error": {
            "code": "invalid_input",
            "message": "`zip` is not valid. Use a string, not integer 94110.",
            "param": "tool.options.zip",
        },
    });
    let data = json!({ "items": [{ "name": "A", "price": 5 }], "next_cursor": "abc" });
    let fake = Fake::new(vec![(400, refusal), ok(data)])?;
    let done = fake.run(&[
        "tool",
        "zillow",
        "search",
        "--zip",
        "94110",
        "--min-price=5",
        "--open",
        "--query",
        "two words",
    ])?;
    assert_eq!(out(&done), "name: A\nprice: 5\n");
    assert_eq!(
        err(&done),
        "[1 result | $0.001]\nFor more, add --cursor abc\n"
    );
    assert_eq!(
        fake.body()?["tool"],
        json!({
            "provider": "zillow",
            "capability": "search",
            "options": { "zip": "94110", "min_price": 5, "open": true, "query": "two words" },
        })
    );
    Ok(())
}

#[test]
fn a_site_alone_lists_its_tools() -> Result<()> {
    let tools = json!({ "tools": [{
        "provider": "reddit",
        "capability": "search",
        "description": "Search Reddit.",
        "price_usd": 0.001,
        "options": { "query": "Required." },
    }] });
    for args in [&["tool", "reddit"][..], &["tools", "reddit"]] {
        let fake = Fake::new(vec![ok(tools.clone())])?;
        let done = fake.run(args)?;
        assert_eq!(
            out(&done),
            "stophy tool reddit search\nSearch Reddit. $0.001 a call.\n  --query  Required.\n"
        );
        assert_eq!(
            fake.body()?,
            json!({ "query": "reddit", "sources": ["tools"] })
        );
    }
    Ok(())
}

#[test]
fn a_single_monitor_cannot_have_a_list_cursor() -> Result<()> {
    let fake = Fake::new(vec![ok(json!({ "id": "mon_1" }))])?;
    let done = fake.run(&["monitor", "list", "mon_1", "--cursor", "next"])?;
    assert!(!done.status.success());
    assert!(err(&done).contains("--cursor"));
    assert!(fake.asked().is_empty());
    Ok(())
}

#[test]
fn a_monitor_update_sends_only_what_changes() -> Result<()> {
    for (args, body) in [
        (&["--pause"][..], json!({ "paused": true })),
        (&["--resume"], json!({ "paused": false })),
        (
            &["--every", "1h", "--field", "price", "--below", "8"],
            json!({ "every": "1h", "alert": { "field": "price", "below": 8.0 } }),
        ),
    ] {
        let fake = Fake::new(vec![ok(json!({ "id": "mon_1" }))])?;
        fake.run(&[&["monitor", "update", "mon_1"][..], args].concat())?;
        assert_eq!(fake.asked()[0].line, "PATCH /v1/monitor/mon_1");
        assert_eq!(fake.body()?, body, "{args:?}");
    }
    let fake = Fake::new(vec![])?;
    let done = fake.run(&["monitor", "update", "mon_1"])?;
    assert!(err(&done).contains("Say what to change"));
    Ok(())
}

#[test]
fn a_crawl_waits_and_joins_every_page() -> Result<()> {
    let item = |at: u64| {
        json!({
            "index": at,
            "url": format!("https://a.com/{at}"),
            "markdown": format!("Text {at}"),
            "metadata": { "title": format!("Page {at}"), "url": format!("https://a.com/{at}") },
        })
    };
    let fake = Fake::new(vec![
        ok(json!({ "id": "crawl_1", "status": "queued" })),
        ok(json!({ "status": "running", "items": [item(0)], "next_cursor": "0" })),
        ok(json!({ "status": "completed", "items": [item(1)], "total_cost_usd": 0.002 })),
    ])?;
    let done = fake.run(&["crawl", "a.com", "--limit", "2"])?;
    assert_eq!(
        out(&done),
        "Page: Page 0\nhttps://a.com/0\n\nText 0\n\n---\n\nPage: Page 1\nhttps://a.com/1\n\nText 1\n"
    );
    let lines: Vec<_> = fake.asked().into_iter().map(|asked| asked.line).collect();
    assert_eq!(
        lines,
        [
            "POST /v1/crawl",
            "GET /v1/crawl/crawl_1",
            "GET /v1/crawl/crawl_1?cursor=0"
        ]
    );
    assert!(err(&done).contains("stophy crawl crawl_1"));
    Ok(())
}

#[test]
fn a_local_file_is_uploaded_with_its_options() -> Result<()> {
    let fake = Fake::new(vec![page("Text")])?;
    fs::write(fake.home.path().join("a.csv"), "x,y")?;
    fake.run(&["parse", "a.csv", "--pages", "1-2"])?;
    let sent = &fake.asked()[0].body;
    assert!(sent.contains("filename=\"a.csv\"") && sent.contains("x,y"));
    assert!(sent.contains(r#"{"pages":"1-2"}"#));
    let done = fake.run(&["parse", "missing.pdf"])?;
    assert!(err(&done).contains("Could not read missing.pdf"));
    Ok(())
}

#[test]
fn login_shows_the_code_and_saves_the_key_for_later_calls() -> Result<()> {
    let start = json!({
        "device_secret": "sth_1", "code": "ABCD-EFGH", "expires_in": 600, "interval": 1,
        "verification_uri": "https://stophy.dev/agent?code=ABCD-EFGH",
    });
    let spent = json!({ "balance_usd": 1.5, "from": "a", "to": "b", "usage": [] });
    let fake = Fake::new(vec![
        (200, start),
        (200, json!({ "status": "pending" })),
        (
            200,
            json!({ "status": "complete", "api_key": "st_from_login" }),
        ),
        (200, spent),
    ])?;
    let done = fake
        .command(&["login"])
        .env_remove("STOPHY_API_KEY")
        .output()?;
    assert!(
        err(&done).contains("Your code: ABCD-EFGH"),
        "{}",
        err(&done)
    );
    assert!(!err(&done).contains("st_from_login"));
    let done = fake
        .command(&["status"])
        .env_remove("STOPHY_API_KEY")
        .env_remove("STOPHY_BASE_URL")
        .output()?;
    assert!(out(&done).contains("Balance: $1.5"), "{}", err(&done));
    let asked = fake.asked();
    assert_eq!(asked[3].key, "Bearer st_from_login");
    assert_eq!(asked[0].key, "");
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn a_login_saved_by_version_2_still_works() -> Result<()> {
    let spent = json!({ "balance_usd": 1.5, "from": "a", "to": "b", "usage": [] });
    let start = json!({
        "device_secret": "sth_1", "code": "ABCD-EFGH", "expires_in": 600, "interval": 1,
        "verification_uri": "https://stophy.dev/agent?code=ABCD-EFGH",
    });
    let fake = Fake::new(vec![
        (200, spent),
        (200, start),
        (200, json!({ "status": "denied" })),
    ])?;
    let settings = fake.home.path().join("settings");
    let file = settings.join("stophy/config.json");
    fs::create_dir_all(settings.join("stophy"))?;
    let saved = json!({
        "apiKey": "st_from_version_2",
        "baseUrl": fake.origin,
        "frontendUrl": "https://stophy.dev",
        "sessionCookie": "cookie",
        "pendingSignups": [{ "code": "c", "claimUrl": "https://a.com", "expiresAt": "2026-01-01" }],
    });
    fs::write(&file, saved.to_string())?;
    let run = |args: &[&str]| {
        fake.command(args)
            .env("XDG_CONFIG_HOME", &settings)
            .env_remove("STOPHY_API_KEY")
            .env_remove("STOPHY_BASE_URL")
            .output()
    };
    let done = run(&["status"])?;
    assert!(out(&done).contains("Balance: $1.5"), "{}", err(&done));
    assert_eq!(fake.asked()[0].key, "Bearer st_from_version_2");
    let done = run(&["login", "--browser"])?;
    assert!(err(&done).contains("denied"), "{}", err(&done));
    let kept: Value = serde_json::from_slice(&fs::read(&file)?)?;
    assert_eq!(kept, saved);
    Ok(())
}

#[test]
fn a_monitor_watches_a_page_when_it_gets_an_address() -> Result<()> {
    for (target, run) in [
        (
            &["example.com"][..],
            json!({ "url": "https://example.com" }),
        ),
        (
            &["http://example.com/a?b=c.d"],
            json!({ "url": "http://example.com/a?b=c.d" }),
        ),
        (
            &["docs.rs/anyhow"],
            json!({ "url": "https://docs.rs/anyhow" }),
        ),
        (&["rust", "1.100"], json!({ "query": "rust 1.100" })),
        (
            &["example.com pricing"],
            json!({ "query": "example.com pricing" }),
        ),
        (&["3.5"], json!({ "query": "3.5" })),
        (&["bun"], json!({ "query": "bun" })),
    ] {
        let fake = Fake::new(vec![ok(json!({ "id": "mon_1" }))])?;
        let rest = ["--every", "1d", "--webhook", "https://a.com/hook"];
        fake.run(&[&["monitor", "create"][..], target, &rest].concat())?;
        assert_eq!(fake.body()?["run"], run, "{target:?}");
    }
    Ok(())
}

#[test]
fn mcp_setup_asks_for_a_key_and_never_prints_it() -> Result<()> {
    let fake = Fake::new(vec![])?;
    let args = ["init", "--skip-auth", "--skip-skills", "--agent"];
    for (agent, advice) in [
        ("codex", "/mcp --bearer-token-env-var STOPHY_API_KEY"),
        ("cursor", "`Authorization: Bearer <your key>`"),
    ] {
        let done = fake.run(&[&args[..], &[agent]].concat())?;
        assert!(err(&done).contains(advice), "{}", err(&done));
        assert!(!err(&done).contains("st_test_key"));
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn an_interrupt_closes_a_browser_nobody_has_seen_yet() -> Result<()> {
    let fake = Fake::new(vec![
        ok(json!({ "id": "br_1" })),
        (NEVER, Value::Null),
        ok(json!({ "status": "stopped", "duration_ms": 2_000, "total_cost_usd": 0.001 })),
    ])?;
    let child = fake
        .command(&["browser", "open", "a.com"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    while fake.asked().len() < 2 {
        thread::sleep(Duration::from_millis(20));
    }
    Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()?;
    let done = child.wait_with_output()?;
    assert!(!done.status.success());
    assert!(err(&done).contains("Browser br_1 is open."));
    assert!(err(&done).contains("Browser br_1 is stopped. It ran for 2 seconds and cost $0.001."));
    assert_eq!(fake.asked()[2].line, "DELETE /v1/browsers/br_1");
    Ok(())
}

#[test]
fn a_first_page_that_does_not_open_closes_the_browser() -> Result<()> {
    let failed = json!({ "action": 0, "message": "It timed out." });
    let page = ok(json!({ "url": "about:blank", "failed": failed }));
    let replies = [
        ok(json!({ "id": "br_1" })),
        page.clone(),
        ok(json!({ "status": "stopped" })),
    ];
    let fake = Fake::new([replies.clone(), replies].concat())?;
    let done = fake.run(&["browser", "open", "a.com"])?;
    assert_eq!(done.status.code(), Some(1));
    assert!(err(&done).contains("It timed out."));
    assert_eq!(out(&done), "");
    let done = fake.run(&["browser", "open", "a.com", "--json"])?;
    assert_eq!(done.status.code(), Some(1));
    assert_eq!(out(&done), format!("{}\n", page.1));
    assert_eq!(fake.asked()[5].line, "DELETE /v1/browsers/br_1");
    Ok(())
}

#[test]
fn a_refused_first_page_closes_the_browser_and_prints_one_answer() -> Result<()> {
    let refusal = json!({
        "success": false,
        "error": { "code": "invalid_input", "message": "`url` is not valid." },
    });
    let fake = Fake::new(vec![
        ok(json!({ "id": "br_1" })),
        (400, refusal.clone()),
        ok(json!({ "status": "stopped" })),
    ])?;
    let done = fake.run(&["browser", "open", "nowhere", "--json"])?;
    assert_eq!(done.status.code(), Some(1));
    assert_eq!(out(&done), format!("{refusal}\n"));
    assert_eq!(fake.asked()[2].line, "DELETE /v1/browsers/br_1");
    Ok(())
}

#[cfg(unix)]
#[test]
fn claude_gets_the_key_through_stdin() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let fake = Fake::new(vec![])?;
    let home = fake.home.path();
    let claude = home.join("claude");
    fs::write(
        &claude,
        "#!/bin/sh\n[ \"$1\" = --version ] && exit\necho \"$@\" > args\ncat > input\n",
    )?;
    fs::set_permissions(&claude, fs::Permissions::from_mode(0o755))?;
    let path = format!("{}:/usr/bin:/bin", home.display());
    fake.command(&["init", "--all", "--skip-auth", "--skip-skills"])
        .env("PATH", path)
        .output()?;
    assert_eq!(
        fs::read_to_string(home.join("args"))?,
        "mcp add-json stophy -\n"
    );
    let input: Value = serde_json::from_slice(&fs::read(home.join("input"))?)?;
    assert_eq!(input["headers"]["Authorization"], "Bearer st_test_key");
    assert_eq!(input["url"], format!("{}/mcp", fake.origin));
    Ok(())
}

#[cfg(unix)]
#[test]
fn links_in_the_folder_never_lead_a_save_outside_it() -> Result<()> {
    use std::os::unix::fs::symlink;
    let fake = Fake::new(vec![page(&long()), page(&long())])?;
    let home = fake.home.path();
    let args = ["scrape", "a.com", "-o", ".stophy/page.md"];
    fs::create_dir(home.join("elsewhere"))?;
    symlink("elsewhere", home.join(".stophy"))?;
    let done = fake.run(&args)?;
    assert_eq!(out(&done), long());
    assert!(err(&done).contains("is a link to another place"));
    assert_eq!(fs::read_dir(home.join("elsewhere"))?.count(), 0);
    fs::remove_file(home.join(".stophy"))?;
    fs::create_dir(home.join(".stophy"))?;
    symlink("../outside", home.join(".stophy/.gitignore"))?;
    fake.run(&args)?;
    assert!(!home.join("outside").exists());
    Ok(())
}

#[test]
fn a_private_monitor_is_asked_for_in_its_run() -> Result<()> {
    let fake = Fake::new(vec![ok(json!({ "id": "mon_1" }))])?;
    fake.run(&[
        "monitor",
        "add",
        "--run",
        r#"{"url":"https://a.com","zero_data_retention":false}"#,
        "--zero-data-retention",
        "--every",
        "1d",
        "--webhook",
        "https://a.com/hook",
    ])?;
    assert_eq!(fake.body()?["run"]["zero_data_retention"], true);
    Ok(())
}

#[test]
fn a_crawl_says_its_id_and_its_planning_cost() -> Result<()> {
    let started = json!({
        "success": true, "data": { "id": "crawl_1", "status": "queued" }, "cost_usd": 0.007,
    });
    let fake = Fake::new(vec![
        (202, started.clone()),
        (202, started),
        ok(json!({ "status": "completed", "items": [] })),
    ])?;
    let done = fake.run(&["crawl", "a.com", "--prompt", "docs", "--no-wait"])?;
    assert_eq!(err(&done), "[$0.007]\n");
    let done = fake.run(&["crawl", "a.com", "--json"])?;
    assert!(err(&done).contains("Crawl crawl_1 started."));
    assert!(serde_json::from_str::<Value>(&out(&done)).is_ok());
    Ok(())
}

#[test]
fn a_key_that_cannot_read_usage_is_still_signed_in() -> Result<()> {
    let refusal = json!({
        "success": false,
        "error": { "code": "forbidden", "message": "You don't have access to this." },
    });
    let fake = Fake::new(vec![
        (403, refusal.clone()),
        (403, refusal.clone()),
        (403, refusal),
    ])?;
    let done = fake.run(&["status"])?;
    assert!(done.status.success());
    assert!(out(&done).contains("Balance: unknown."));
    let done = fake.run(&["status", "--json"])?;
    assert!(done.status.success());
    assert_eq!(out(&done), "{\"balance_usd\":null}\n");
    let done = fake.run(&["status", "-o", "status.txt"])?;
    assert!(done.status.success());
    assert!(fs::read_to_string(fake.home.path().join("status.txt"))?.contains("Balance: unknown."));
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_is_a_failure() -> Result<()> {
    let fake = Fake::new(vec![page("Text")])?;
    let done = fake
        .command(&["scrape", "a.com"])
        .stdout(fs::File::options().write(true).open("/dev/full")?)
        .output()?;
    assert_eq!(done.status.code(), Some(1));
    assert!(err(&done).contains("Could not print the answer"));
    Ok(())
}

#[test]
fn old_and_misspelled_commands_say_what_to_use() -> Result<()> {
    let fake = Fake::new(vec![])?;
    for (args, advice) in [
        (
            &["extract", "--urls", "a"][..],
            "stophy scrape <url> --schema",
        ),
        (&["batch", "scrape"], "stophy crawl <url>"),
        (
            &["scrape", "a.com", "--parser", "reddit-post"],
            "stophy tool reddit",
        ),
        (&["search", "a", "--limt", "3"], "--limit"),
        (&["serch", "a"], "search"),
        (&["mcp"], "https://api.stophy.dev/mcp"),
    ] {
        let done = fake.run(args)?;
        assert!(!done.status.success());
        assert!(err(&done).contains(advice), "{args:?}: {}", err(&done));
    }
    let done = fake
        .command(&["search", "a"])
        .env_remove("STOPHY_API_KEY")
        .output()?;
    assert!(err(&done).contains("Run `stophy login`"));
    Ok(())
}
