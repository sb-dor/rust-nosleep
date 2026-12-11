use crate::error::ApiError;
use crate::models::Article;
use crate::reddit::RedditApi;
use async_trait::async_trait;
use std::rc::Rc;

#[async_trait(?Send)]
pub trait ArticleRepository {
    async fn article(&self, id: &str) -> Result<Article, ApiError>;
}

pub struct ArticleRepositoryImpl {
    api: Rc<dyn RedditApi>,
}

impl ArticleRepositoryImpl {
    pub fn new(api: Rc<dyn RedditApi>) -> Self {
        Self { api }
    }
}

#[async_trait(?Send)]
impl ArticleRepository for ArticleRepositoryImpl {
    async fn article(&self, id: &str) -> Result<Article, ApiError> {
        self.api.fetch_article(id).await
    }
}
