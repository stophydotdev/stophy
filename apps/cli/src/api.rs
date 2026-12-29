use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use reqwest::{
    Method, RequestBuilder, Url,
    header::{AUTHORIZATION, HeaderMap, HeaderValue},
    multipart::Form,
};
use serde_json::Value;

use crate::config::{self, Config};

const DEADLINE: Duration = Duration::from_secs(300);

pub struct Api {
    http: reqwest::Client,
    origin: Url,
}

pub struct Answer {
    pub text: String,
    pub body: Value,
}

#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct Refused {
    pub status: u16,
    pub code: String,
    pub message: String,
    pub request_id: Option<String>,
    pub text: String,
    pub body: Value,
}

impl Answer {
    pub fn data(&self) -> &Value {
        if self.body["success"] == true {
            &self.body["data"]
        } else {
            &self.body
        }
    }
}

impl Refused {
    fn new(status: u16, request_id: Option<String>, text: String, body: Value) -> Self {
        let error = &body["error"];
        Self {
            status,
            code: error["code"]
                .as_str()
                .map_or_else(|| format!("http_{status}"), str::to_owned),
            message: error["message"].as_str().map_or_else(
                || "Stophy sent an answer this command can't read.".to_owned(),
                str::to_owned,
            ),
            request_id: body["request_id"]
                .as_str()
                .map(str::to_owned)
                .or(request_id),
            text,
            body,
        }
    }

    pub fn next(&self) -> String {
        match self.code.as_str() {
            "unauthorized" => "Run `stophy login`, or check STOPHY_API_KEY.",
            "insufficient_balance" => "Add balance at https://stophy.dev/billing.",
            "forbidden" | "sso_required" => {
                "Use another key. Manage keys at https://stophy.dev/dashboard/api-keys."
            }
            "invalid_input" if self.about_a_tool() => {
                "Run `stophy tool <site>` to see each tool and its options."
            }
            "invalid_input" => "Add --help to the command to see its options.",
            "not_found" | "site_not_found" => "Check the address or id.",
            "conflict" => "Fix what the message says, then run it again.",
            "payload_too_large" | "page_too_large" => "Try a smaller page or file.",
            "blocked" => "For a page, try `stophy scrape <url> --proxy premium`.",
            "unsupported_content" => "For a document, try `stophy parse <url>`.",
            "rate_limited" => "Wait, then run it again.",
            "charge_unresolved" => {
                let receipt = self.body["receipt"].as_str().unwrap_or_default();
                let id = receipt.rsplit('/').next().unwrap_or_default();
                return format!("Don't run it again yet. Check it with `stophy usage {id}`.");
            }
            _ => "Run it again in a moment.",
        }
        .to_owned()
    }

    fn about_a_tool(&self) -> bool {
        self.body["error"]["param"]
            .as_str()
            .is_some_and(|param| param.starts_with("tool"))
    }
}

pub fn address(text: &str) -> String {
    if text.contains("://") {
        text.to_owned()
    } else {
        format!("https://{text}")
    }
}

pub fn page(text: &str) -> Option<String> {
    if text.contains(char::is_whitespace) {
        return None;
    }
    if text.contains("://") {
        return Some(text.to_owned());
    }
    let host = text.split(['/', '?', '#', ':']).next()?;
    let (name, ending) = host.rsplit_once('.')?;
    let site = !name.is_empty()
        && !host.contains('@')
        && ending.len() > 1
        && ending.chars().all(char::is_alphabetic);
    site.then(|| address(text))
}

pub fn origin(text: &str) -> Result<Url> {
    Url::parse(text)
        .ok()
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .filter(|url| url.username().is_empty() && url.password().is_none())
        .context("STOPHY_BASE_URL must be an address like https://api.stophy.dev.")
}

pub fn http(headers: HeaderMap) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(concat!("stophy-cli/", env!("CARGO_PKG_VERSION")))
        .default_headers(headers)
        .connect_timeout(Duration::from_secs(10))
        .timeout(DEADLINE)
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}

impl Api {
    pub fn connect() -> Result<Self> {
        let config = Config::load()?;
        let key = config
            .key()
            .context("You are not signed in. Run `stophy login`, or set STOPHY_API_KEY.")?;
        Self::with(&config.origin(), Some(&key))
    }

    pub fn with(address: &str, key: Option<&str>) -> Result<Self> {
        let mut headers = HeaderMap::new();
        if let Some(agent) = config::agent() {
            headers.insert("x-stophy-agent", HeaderValue::from_str(&agent)?);
        }
        if let Some(key) = key {
            let mut value = HeaderValue::from_str(&format!("Bearer {key}")).map_err(|_| {
                anyhow!("The API key has characters no key has. Run `stophy login`, or check STOPHY_API_KEY.")
            })?;
            value.set_sensitive(true);
            headers.insert(AUTHORIZATION, value);
        }
        Ok(Self {
            http: http(headers)?,
            origin: origin(address)?,
        })
    }

    pub async fn get(&self, path: &[&str], query: &[(&str, &str)]) -> Result<Answer> {
        self.send(self.request(Method::GET, path)?.query(query))
            .await
    }

    pub async fn post(&self, path: &[&str], body: &Value) -> Result<Answer> {
        self.send(self.request(Method::POST, path)?.json(body))
            .await
    }

    pub async fn patch(&self, path: &[&str], body: &Value) -> Result<Answer> {
        self.send(self.request(Method::PATCH, path)?.json(body))
            .await
    }

    pub async fn upload(&self, path: &[&str], form: Form) -> Result<Answer> {
        self.send(self.request(Method::POST, path)?.multipart(form))
            .await
    }

    pub async fn delete(&self, path: &[&str]) -> Result<Answer> {
        self.send(self.request(Method::DELETE, path)?).await
    }

    fn request(&self, method: Method, path: &[&str]) -> Result<RequestBuilder> {
        let mut url = self.origin.clone();
        url.path_segments_mut()
            .map_err(|()| anyhow!("STOPHY_BASE_URL can't have paths added to it."))?
            .clear()
            .push("v1")
            .extend(path);
        Ok(self.http.request(method, url))
    }

    async fn send(&self, request: RequestBuilder) -> Result<Answer> {
        let reply = request.send().await.map_err(|error| self.lost(&error))?;
        let status = reply.status();
        let request_id = reply
            .headers()
            .get("x-request-id")
            .and_then(|id| id.to_str().ok())
            .map(str::to_owned);
        let text = reply.text().await.map_err(|error| self.lost(&error))?;
        let body: Value = serde_json::from_str(&text).unwrap_or_default();
        if status.is_success() && (text.is_empty() || !body.is_null()) {
            return Ok(Answer { text, body });
        }
        Err(Refused::new(status.as_u16(), request_id, text, body).into())
    }

    fn lost(&self, error: &reqwest::Error) -> anyhow::Error {
        if error.is_connect() {
            return anyhow!(
                "Could not reach {}. Check your connection.",
                self.origin.origin().ascii_serialization()
            );
        }
        anyhow!("The answer never arrived. Run `stophy usage` to see if it was charged.")
    }
}
