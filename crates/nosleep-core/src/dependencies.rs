//! Pure DI: one immutable struct, built once at startup by the app binary. No statics,
//! no DI crate. The UI receives this (through the toolkit's context) and uses only the
//! controllers; it cannot reach a repository or the HTTP client.

use crate::article::{ArticleController, ArticleRepositoryImpl};
use crate::feed::{FeedController, FeedRepositoryImpl};
use crate::reddit::RedditApi;
use crate::time_ago::Clock;
use std::rc::Rc;

pub const PAGE_SIZE: u32 = 10;

/// Build-time / startup configuration (the Rust form of `--dart-define`).
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// `owner/name` of the GitHub repository bug reports go to.
    pub issues_repo: String,
    /// Shown in bug reports, e.g. `NoSleep 0.1.0 (web)`.
    pub app_info: String,
}

#[derive(Clone)]
pub struct Dependencies {
    pub feed: Rc<FeedController>,
    pub article: Rc<ArticleController>,
    pub clock: Rc<dyn Clock>,
    pub config: AppConfig,
}

impl Dependencies {
    pub fn new(api: Rc<dyn RedditApi>, clock: Rc<dyn Clock>, config: AppConfig) -> Self {
        let feed_repo = Rc::new(FeedRepositoryImpl::new(api.clone(), PAGE_SIZE));
        let article_repo = Rc::new(ArticleRepositoryImpl::new(api));
        Self {
            feed: Rc::new(FeedController::new(feed_repo)),
            article: Rc::new(ArticleController::new(article_repo)),
            clock,
            config,
        }
    }
}
