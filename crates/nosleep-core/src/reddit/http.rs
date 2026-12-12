//! `RedditApi` over HTTP (reqwest). Works natively and in the browser (wasm).

use super::{parse, RedditApi};
use crate::error::{describe, ApiError, NetworkFailure};
use crate::models::{Article, FeedPage, SortMode};
use async_trait::async_trait;

pub const DEFAULT_BASE_URL: &str = "https://www.reddit.com";

pub struct HttpRedditApi {
    client: reqwest::Client,
    base_url: String,
}

impl HttpRedditApi {
    /// `base_url` has no trailing slash. In the browser Reddit blocks cross-origin
    /// reads, so a web build points this at its own proxy (see docs).
    pub fn new(base_url: impl Into<String>) -> Result<Self, ApiError> {
        let builder = reqwest::Client::builder();
        // Browsers forbid setting User-Agent; native clients must identify themselves.
        #[cfg(not(target_arch = "wasm32"))]
        let builder = builder
            .user_agent("nosleep-reader/0.1 (open-source reader)")
            .timeout(std::time::Duration::from_secs(20));
        Ok(Self {
            client: builder.build().map_err(network_error)?,
            base_url: base_url.into().trim_end_matches('/').to_owned(),
        })
    }

    async fn get_text(&self, url: url::Url) -> Result<String, ApiError> {
        let resp = self.client.get(url).send().await.map_err(network_error)?;
        match resp.status().as_u16() {
            200..=299 => resp.text().await.map_err(network_error),
            429 => Err(ApiError::RateLimited),
            403 | 404 | 410 => Err(ApiError::NotFound),
            other => Err(ApiError::Status(other)),
        }
    }
}

/// Turns a transport failure into a typed `ApiError`, keeping the cause chain for the log.
fn network_error(e: reqwest::Error) -> ApiError {
    #[cfg(not(target_arch = "wasm32"))]
    let connect = e.is_connect();
    // The browser's `fetch` does not say why it failed.
    #[cfg(target_arch = "wasm32")]
    let connect = false;
    let kind = if e.is_timeout() {
        NetworkFailure::Timeout
    } else if connect {
        NetworkFailure::Connect
    } else {
        NetworkFailure::Other
    };
    ApiError::Network {
        kind,
        detail: describe(&e),
    }
}

/// Reddit names are `[A-Za-z0-9_]`; anything else would let a user steer the URL path.
fn is_safe_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Builds the feed URL. Public for tests.
pub fn feed_url(
    base: &str,
    subreddit: &str,
    sort: SortMode,
    after: Option<&str>,
    limit: u32,
) -> Result<url::Url, ApiError> {
    if !is_safe_name(subreddit) {
        return Err(ApiError::NotFound);
    }
    let mut url = url::Url::parse(&format!("{base}/r/{subreddit}/{}.json", sort.as_path()))
        .map_err(|e| ApiError::Malformed(e.to_string()))?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("limit", &limit.to_string());
        q.append_pair("raw_json", "1");
        if let Some(a) = after {
            q.append_pair("after", a);
        }
    }
    Ok(url)
}

pub fn article_url(base: &str, id: &str) -> Result<url::Url, ApiError> {
    if !is_safe_name(id) {
        return Err(ApiError::NotFound);
    }
    url::Url::parse(&format!("{base}/comments/{id}.json?raw_json=1"))
        .map_err(|e| ApiError::Malformed(e.to_string()))
}

#[async_trait(?Send)]
impl RedditApi for HttpRedditApi {
    async fn fetch_feed(
        &self,
        subreddit: &str,
        sort: SortMode,
        after: Option<&str>,
        limit: u32,
    ) -> Result<FeedPage, ApiError> {
        let url = feed_url(&self.base_url, subreddit, sort, after, limit)?;
        parse::parse_feed(&self.get_text(url).await?)
    }

    async fn fetch_article(&self, id: &str) -> Result<Article, ApiError> {
        let url = article_url(&self.base_url, id)?;
        parse::parse_article(&self.get_text(url).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_url_has_cursor_and_raw_json() {
        let u = feed_url(
            "https://x.test",
            "nosleep",
            SortMode::Top,
            Some("t3_abc"),
            10,
        )
        .unwrap();
        assert_eq!(
            u.as_str(),
            "https://x.test/r/nosleep/top.json?limit=10&raw_json=1&after=t3_abc"
        );
    }

    #[test]
    fn unsafe_names_are_rejected() {
        for bad in ["", "a/b", "../x", "a?b", "a b", "ü"] {
            assert_eq!(
                feed_url("https://x.test", bad, SortMode::New, None, 10),
                Err(ApiError::NotFound),
                "{bad:?}"
            );
        }
        assert_eq!(
            article_url("https://x.test", "a/b"),
            Err(ApiError::NotFound)
        );
    }
}
