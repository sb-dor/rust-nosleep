use super::data::ArticleRepository;
use crate::error::AppError;
use crate::models::Article;
use crate::state::{handle, SettleGuard, StateCell};
use futures::lock::Mutex;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ArticleData {
    /// Id that was asked for (so a view can retry).
    pub id: String,
    pub article: Option<Article>,
    /// Load failed: shown in place of the article, with a retry.
    pub error: Option<AppError>,
    pub loaded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArticleState {
    Idle(ArticleData),
    Processing(ArticleData),
    Successful(ArticleData),
    Error { data: ArticleData, error: AppError },
}

impl ArticleState {
    pub fn data(&self) -> &ArticleData {
        match self {
            ArticleState::Idle(d) | ArticleState::Processing(d) | ArticleState::Successful(d) => d,
            ArticleState::Error { data, .. } => data,
        }
    }
}

impl ArticleState {
    /// The state an interrupted action leaves behind: `Idle` with the data as it is now.
    pub fn settled(&self) -> ArticleState {
        ArticleState::Idle(self.data().clone())
    }
}

impl Default for ArticleState {
    fn default() -> Self {
        ArticleState::Idle(ArticleData::default())
    }
}

pub struct ArticleController {
    repo: Rc<dyn ArticleRepository>,
    cell: StateCell<ArticleState>,
    queue: Mutex<()>,
}

impl ArticleController {
    pub fn new(repo: Rc<dyn ArticleRepository>) -> Self {
        Self {
            repo,
            cell: StateCell::new(ArticleState::default()),
            queue: Mutex::new(()),
        }
    }

    pub fn state(&self) -> ArticleState {
        self.cell.get()
    }

    pub fn subscribe(&self, listener: impl Fn(&ArticleState) + 'static) {
        self.cell.subscribe(listener);
    }

    /// Loads one article. Also the retry: call it again with the same id.
    pub async fn load(&self, id: &str) {
        let _turn = self.queue.lock().await;
        let mut data = ArticleData {
            id: id.to_owned(),
            ..ArticleData::default()
        };
        let settle = SettleGuard::new(&self.cell, ArticleState::settled);
        self.cell.set(ArticleState::Processing(data.clone()));
        match handle(self.repo.article(id)).await {
            Ok(article) => {
                data.article = Some(article);
                data.loaded = true;
                self.cell.set(ArticleState::Successful(data.clone()));
            }
            Err(error) => {
                data.error = Some(error.clone());
                data.loaded = true;
                self.cell.set(ArticleState::Error {
                    data: data.clone(),
                    error,
                });
            }
        }
        settle.done(ArticleState::Idle(data));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ApiError;
    use async_trait::async_trait;
    use futures::executor::block_on;

    struct Fake(Result<Article, ApiError>);
    #[async_trait(?Send)]
    impl ArticleRepository for Fake {
        async fn article(&self, _id: &str) -> Result<Article, ApiError> {
            self.0.clone()
        }
    }

    #[test]
    fn success_keeps_article_in_idle() {
        let c = ArticleController::new(Rc::new(Fake(Ok(Article::default()))));
        block_on(c.load("abc"));
        let d = c.state().data().clone();
        assert!(matches!(c.state(), ArticleState::Idle(_)));
        assert!(d.article.is_some() && d.error.is_none() && d.loaded);
        assert_eq!(d.id, "abc");
    }

    #[test]
    fn failure_keeps_error_and_id_for_retry() {
        let c = ArticleController::new(Rc::new(Fake(Err(ApiError::RateLimited))));
        block_on(c.load("abc"));
        let d = c.state().data().clone();
        assert!(d.article.is_none());
        assert_eq!(d.error, Some(AppError::Api(ApiError::RateLimited)));
        assert_eq!(d.id, "abc");
    }

    struct Hanging;
    #[async_trait(?Send)]
    impl ArticleRepository for Hanging {
        async fn article(&self, _id: &str) -> Result<Article, ApiError> {
            futures::future::pending().await
        }
    }

    #[test]
    fn cancelled_load_does_not_stay_processing() {
        let c = ArticleController::new(Rc::new(Hanging));
        crate::state::start_then_cancel(c.load("abc"));
        assert!(matches!(c.state(), ArticleState::Idle(_)));
        assert_eq!(c.state().data().id, "abc", "the id stays for a retry");
    }
}
