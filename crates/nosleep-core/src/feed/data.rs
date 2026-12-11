use crate::error::ApiError;
use crate::models::{FeedPage, SortMode};
use crate::reddit::RedditApi;
use async_trait::async_trait;
use std::rc::Rc;

/// What the controller needs. Stateless; implemented over the network or a fake.
#[async_trait(?Send)]
pub trait FeedRepository {
    async fn page(
        &self,
        subreddit: &str,
        sort: SortMode,
        after: Option<&str>,
    ) -> Result<FeedPage, ApiError>;
}

pub struct FeedRepositoryImpl {
    api: Rc<dyn RedditApi>,
    page_size: u32,
}

impl FeedRepositoryImpl {
    pub fn new(api: Rc<dyn RedditApi>, page_size: u32) -> Self {
        Self { api, page_size }
    }
}

#[async_trait(?Send)]
impl FeedRepository for FeedRepositoryImpl {
    async fn page(
        &self,
        subreddit: &str,
        sort: SortMode,
        after: Option<&str>,
    ) -> Result<FeedPage, ApiError> {
        self.api
            .fetch_feed(subreddit, sort, after, self.page_size)
            .await
    }
}
