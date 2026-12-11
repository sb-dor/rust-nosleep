//! The models the whole app shares. Raw JSON is read in `reddit::parse` and never leaks:
//! everything above it sees only these types.

/// Sorting of a subreddit feed. Reddit endpoint name = `as_path()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SortMode {
    #[default]
    New,
    Top,
    Controversial,
    Hot,
}

impl SortMode {
    pub const ALL: [SortMode; 4] = [
        SortMode::New,
        SortMode::Top,
        SortMode::Controversial,
        SortMode::Hot,
    ];

    pub fn as_path(self) -> &'static str {
        match self {
            SortMode::New => "new",
            SortMode::Top => "top",
            SortMode::Controversial => "controversial",
            SortMode::Hot => "hot",
        }
    }
}

/// A post as shown in the feed and at the top of an article.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Post {
    pub id: String,
    pub title: String,
    pub author: String,
    /// Markdown body (Reddit `selftext`), already unescaped (`raw_json=1`).
    pub selftext: String,
    pub subreddit: String,
    pub permalink: String,
    pub score: i64,
    pub num_comments: u32,
    pub created_utc: i64,
    pub over_18: bool,
    pub spoiler: bool,
    pub stickied: bool,
}

/// One comment, already placed in a flat, depth-first list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Comment {
    pub id: String,
    pub author: String,
    pub body: String,
    pub score: i64,
    pub created_utc: i64,
    /// 0 for top-level comments.
    pub depth: u32,
    pub stickied: bool,
    pub locked: bool,
}

/// A post with its flattened comment tree.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Article {
    pub post: Post,
    pub comments: Vec<Comment>,
    /// Total number of comments hidden behind "more" stubs.
    pub hidden_replies: u32,
}

/// One page of the feed. `after` is Reddit's cursor; `None` means the end.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FeedPage {
    pub posts: Vec<Post>,
    pub after: Option<String>,
}
