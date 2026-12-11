//! Reddit access: the `RedditApi` trait, its HTTP implementation, wire parsing and a
//! built-in demo implementation (offline development, screenshots, tests).

pub mod demo;
pub mod http;
pub mod parse;

use crate::error::ApiError;
use crate::models::{Article, FeedPage, SortMode};
use async_trait::async_trait;

/// What the repositories need from the network. `?Send`: UI runtimes (browser, a
/// desktop main thread) are single-threaded, so futures need not be `Send`.
#[async_trait(?Send)]
pub trait RedditApi {
    /// One page of a subreddit feed. `after` is the cursor from the previous page.
    async fn fetch_feed(
        &self,
        subreddit: &str,
        sort: SortMode,
        after: Option<&str>,
        limit: u32,
    ) -> Result<FeedPage, ApiError>;

    /// A post and its comments by post id (without the `t3_` prefix).
    async fn fetch_article(&self, id: &str) -> Result<Article, ApiError>;
}
