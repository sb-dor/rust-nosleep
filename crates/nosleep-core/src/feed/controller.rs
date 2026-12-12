use super::data::FeedRepository;
use crate::error::AppError;
use crate::models::{Post, SortMode};
use crate::state::{handle, SettleGuard, StateCell};
use futures::lock::Mutex;
use std::rc::Rc;

/// Everything the feed screen shows. Travels through all four states unchanged, so the
/// screen never loses its list while something is loading.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FeedData {
    pub subreddit: String,
    pub sort: SortMode,
    pub posts: Vec<Post>,
    /// Reddit cursor of the NEXT page. Lives here, never in a controller field, so a
    /// failed page cannot advance it and leave a hole in the list.
    pub after: Option<String>,
    pub has_more: bool,
    /// The first load failed: shown in place of the list, with a retry.
    pub error: Option<AppError>,
    /// A following page failed: the list stays, a footer offers a retry.
    pub page_error: Option<AppError>,
    /// At least one load finished (distinguishes "empty" from "not loaded yet").
    pub loaded: bool,
}

/// One recipe, four states, every one carrying the data.
#[derive(Debug, Clone, PartialEq)]
pub enum FeedState {
    Idle(FeedData),
    Processing(FeedData),
    Successful(FeedData),
    Error { data: FeedData, error: AppError },
}

impl FeedState {
    pub fn data(&self) -> &FeedData {
        match self {
            FeedState::Idle(d) | FeedState::Processing(d) | FeedState::Successful(d) => d,
            FeedState::Error { data, .. } => data,
        }
    }
    /// The state an interrupted action leaves behind: `Idle` with the data as it is now.
    pub fn settled(&self) -> FeedState {
        FeedState::Idle(self.data().clone())
    }
    pub fn is_processing(&self) -> bool {
        matches!(self, FeedState::Processing(_))
    }
}

impl Default for FeedState {
    fn default() -> Self {
        FeedState::Idle(FeedData::default())
    }
}

pub struct FeedController {
    repo: Rc<dyn FeedRepository>,
    cell: StateCell<FeedState>,
    /// One queue per controller: `load` and `paginate` never interleave.
    queue: Mutex<()>,
}

impl FeedController {
    pub fn new(repo: Rc<dyn FeedRepository>) -> Self {
        Self {
            repo,
            cell: StateCell::new(FeedState::default()),
            queue: Mutex::new(()),
        }
    }

    pub fn state(&self) -> FeedState {
        self.cell.get()
    }

    pub fn subscribe(&self, listener: impl Fn(&FeedState) + 'static) {
        self.cell.subscribe(listener);
    }

    fn data(&self) -> FeedData {
        self.cell.get().data().clone()
    }

    /// Fetches page 1 and resets the list. The filter (subreddit, sort) is passed on
    /// every call; the controller keeps no query field of its own.
    pub async fn load(&self, subreddit: &str, sort: SortMode) {
        let _turn = self.queue.lock().await;
        let mut data = FeedData {
            subreddit: subreddit.to_owned(),
            sort,
            ..FeedData::default()
        };
        let settle = SettleGuard::new(&self.cell, FeedState::settled);
        self.cell.set(FeedState::Processing(data.clone()));
        match handle(self.repo.page(subreddit, sort, None)).await {
            Ok(page) => {
                data.has_more = page.after.is_some();
                data.after = page.after;
                data.posts = dedupe(Vec::new(), page.posts);
                data.loaded = true;
                self.cell.set(FeedState::Successful(data.clone()));
            }
            Err(error) => {
                data.error = Some(error.clone());
                data.loaded = true;
                self.cell.set(FeedState::Error {
                    data: data.clone(),
                    error,
                });
            }
        }
        settle.done(FeedState::Idle(data));
    }

    /// Appends the next page. Safe to call on every scroll event near the bottom.
    pub async fn paginate(&self) {
        // Guard 1: nothing to fetch, queue nothing.
        let first = self.data();
        if !first.has_more || first.after.is_none() {
            return;
        }
        let wanted_cursor = first.after.clone();

        let _turn = self.queue.lock().await;
        // Guard 2: a call ahead of us in the queue may have loaded this very page, or a
        // `load` may have reset the list. Compare the cursor we were called for.
        let mut data = self.data();
        if !data.has_more || data.after != wanted_cursor {
            return;
        }
        let settle = SettleGuard::new(&self.cell, FeedState::settled);
        self.cell.set(FeedState::Processing(data.clone()));
        match handle(
            self.repo
                .page(&data.subreddit, data.sort, data.after.as_deref()),
        )
        .await
        {
            Ok(page) => {
                data.has_more = page.after.is_some();
                data.after = page.after;
                data.posts = dedupe(std::mem::take(&mut data.posts), page.posts);
                data.page_error = None;
                self.cell.set(FeedState::Successful(data.clone()));
            }
            Err(error) => {
                // The list and the cursor stay as they were; only the error is added.
                data.page_error = Some(error.clone());
                self.cell.set(FeedState::Error {
                    data: data.clone(),
                    error,
                });
            }
        }
        settle.done(FeedState::Idle(data));
    }
}

/// Appends `incoming` to `existing`, skipping ids already present (Reddit can repeat a
/// post between pages when new posts shift the listing).
fn dedupe(mut existing: Vec<Post>, incoming: Vec<Post>) -> Vec<Post> {
    let mut seen: std::collections::HashSet<String> =
        existing.iter().map(|p| p.id.clone()).collect();
    for p in incoming {
        if seen.insert(p.id.clone()) {
            existing.push(p);
        }
    }
    existing
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ApiError;
    use crate::models::FeedPage;
    use async_trait::async_trait;
    use futures::executor::block_on;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    /// Pending once, so two calls can really be in flight together.
    async fn yield_now() {
        let mut yielded = false;
        futures::future::poll_fn(move |cx| {
            if yielded {
                std::task::Poll::Ready(())
            } else {
                yielded = true;
                cx.waker().wake_by_ref();
                std::task::Poll::Pending
            }
        })
        .await
    }

    /// Hand-written fake: answers from a script and records the cursors it was asked for.
    struct FakeRepo {
        script: RefCell<VecDeque<Result<FeedPage, ApiError>>>,
        asked: RefCell<Vec<Option<String>>>,
    }
    impl FakeRepo {
        fn new(script: Vec<Result<FeedPage, ApiError>>) -> Rc<Self> {
            Rc::new(Self {
                script: RefCell::new(script.into()),
                asked: RefCell::new(vec![]),
            })
        }
    }
    #[async_trait(?Send)]
    impl FeedRepository for FakeRepo {
        async fn page(
            &self,
            _s: &str,
            _o: SortMode,
            after: Option<&str>,
        ) -> Result<FeedPage, ApiError> {
            self.asked.borrow_mut().push(after.map(str::to_owned));
            yield_now().await;
            self.script
                .borrow_mut()
                .pop_front()
                .expect("script exhausted")
        }
    }

    fn post(id: &str) -> Post {
        Post {
            id: id.into(),
            ..Post::default()
        }
    }
    fn page(ids: &[&str], after: Option<&str>) -> Result<FeedPage, ApiError> {
        Ok(FeedPage {
            posts: ids.iter().map(|i| post(i)).collect(),
            after: after.map(Into::into),
        })
    }
    fn names(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
        log.borrow().clone()
    }
    fn record(c: &FeedController) -> Rc<RefCell<Vec<String>>> {
        let log = Rc::new(RefCell::new(vec![]));
        let l = log.clone();
        c.subscribe(move |s| {
            l.borrow_mut().push(
                match s {
                    FeedState::Idle(_) => "idle",
                    FeedState::Processing(_) => "processing",
                    FeedState::Successful(_) => "successful",
                    FeedState::Error { .. } => "error",
                }
                .to_owned(),
            )
        });
        log
    }

    #[test]
    fn load_goes_processing_successful_idle() {
        let c = FeedController::new(FakeRepo::new(vec![page(&["a", "b"], Some("t3_b"))]));
        let log = record(&c);
        block_on(c.load("nosleep", SortMode::New));
        assert_eq!(names(&log), ["processing", "successful", "idle"]);
        let d = c.state().data().clone();
        assert_eq!(d.posts.len(), 2);
        assert!(d.has_more && d.loaded);
        assert_eq!(d.after.as_deref(), Some("t3_b"));
    }

    #[test]
    fn first_load_error_keeps_error_in_data_after_idle() {
        let c = FeedController::new(FakeRepo::new(vec![Err(ApiError::NotFound)]));
        let log = record(&c);
        block_on(c.load("nosleep", SortMode::New));
        assert_eq!(names(&log), ["processing", "error", "idle"]);
        assert!(matches!(c.state(), FeedState::Idle(_)));
        assert_eq!(
            c.state().data().error,
            Some(AppError::Api(ApiError::NotFound))
        );
    }

    #[test]
    fn paginate_appends_uses_cursor_and_stops_at_the_end() {
        let repo = FakeRepo::new(vec![page(&["a"], Some("t3_a")), page(&["b"], None)]);
        let c = FeedController::new(repo.clone());
        block_on(c.load("nosleep", SortMode::Hot));
        block_on(c.paginate());
        assert_eq!(c.state().data().posts.len(), 2);
        assert!(!c.state().data().has_more);
        block_on(c.paginate()); // no more: queues nothing, asks nothing
        assert_eq!(*repo.asked.borrow(), vec![None, Some("t3_a".to_owned())]);
    }

    #[test]
    fn failed_page_keeps_list_and_cursor() {
        let repo = FakeRepo::new(vec![
            page(&["a"], Some("t3_a")),
            Err(ApiError::Network {
                kind: crate::error::NetworkFailure::Connect,
                detail: "down".into(),
            }),
            page(&["b"], None),
        ]);
        let c = FeedController::new(repo.clone());
        block_on(c.load("nosleep", SortMode::New));
        block_on(c.paginate());
        let d = c.state().data().clone();
        assert_eq!(d.posts.len(), 1, "list is NOT wiped by a failed page");
        assert_eq!(d.after.as_deref(), Some("t3_a"), "cursor did not advance");
        assert!(d.page_error.is_some() && d.error.is_none());
        block_on(c.paginate()); // retry asks for the same cursor
        assert_eq!(c.state().data().posts.len(), 2);
        assert!(c.state().data().page_error.is_none());
        assert_eq!(repo.asked.borrow()[1], repo.asked.borrow()[2]);
    }

    #[test]
    fn duplicate_ids_between_pages_are_skipped() {
        let c = FeedController::new(FakeRepo::new(vec![
            page(&["a", "b"], Some("t3_b")),
            page(&["b", "c"], None),
        ]));
        block_on(c.load("nosleep", SortMode::New));
        block_on(c.paginate());
        let ids: Vec<_> = c
            .state()
            .data()
            .posts
            .iter()
            .map(|p| p.id.clone())
            .collect();
        assert_eq!(ids, ["a", "b", "c"]);
    }

    #[test]
    fn two_queued_paginates_fetch_one_page() {
        // A burst of scroll events: both calls see the same cursor; the second must not
        // fetch page 3 when it finally gets its turn.
        let repo = FakeRepo::new(vec![
            page(&["a"], Some("t3_a")),
            page(&["b"], Some("t3_b")),
            page(&["c"], None),
        ]);
        let c = FeedController::new(repo.clone());
        block_on(c.load("nosleep", SortMode::New));
        block_on(async {
            futures::join!(c.paginate(), c.paginate());
        });
        assert_eq!(repo.asked.borrow().len(), 2, "load + exactly one page");
        assert_eq!(c.state().data().posts.len(), 2);
    }

    #[test]
    fn load_resets_the_list() {
        let c = FeedController::new(FakeRepo::new(vec![
            page(&["a"], Some("t3_a")),
            page(&["x"], None),
        ]));
        block_on(c.load("nosleep", SortMode::New));
        block_on(c.load("other", SortMode::Top));
        let d = c.state().data().clone();
        assert_eq!(d.subreddit, "other");
        assert_eq!(d.sort, SortMode::Top);
        assert_eq!(d.posts.len(), 1);
    }

    /// A repository whose request never finishes.
    struct HangingRepo;
    #[async_trait(?Send)]
    impl FeedRepository for HangingRepo {
        async fn page(
            &self,
            _s: &str,
            _o: SortMode,
            _a: Option<&str>,
        ) -> Result<FeedPage, ApiError> {
            futures::future::pending().await
        }
    }

    #[test]
    fn cancelled_load_does_not_stay_processing() {
        let c = FeedController::new(Rc::new(HangingRepo));
        let log = record(&c);
        crate::state::start_then_cancel(c.load("nosleep", SortMode::New));
        assert_eq!(names(&log), ["processing", "idle"]);
        assert!(matches!(c.state(), FeedState::Idle(_)));
    }

    #[test]
    fn cancelled_load_frees_the_queue() {
        let c = FeedController::new(Rc::new(HangingRepo));
        crate::state::start_then_cancel(c.load("nosleep", SortMode::New));
        // The lock went away with the dropped future: nothing waits behind a dead call.
        assert!(c.queue.try_lock().is_some());
    }

    #[test]
    fn cancelled_page_keeps_the_list() {
        let repo = FakeRepo::new(vec![page(&["a"], Some("t3_a"))]);
        let c = FeedController::new(repo);
        block_on(c.load("nosleep", SortMode::New));
        // The fake yields once before answering, so the page request is parked here.
        crate::state::start_then_cancel(c.paginate());
        let st = c.state();
        assert!(matches!(st, FeedState::Idle(_)));
        assert_eq!(st.data().posts.len(), 1);
        assert_eq!(st.data().after.as_deref(), Some("t3_a"));
    }
}
