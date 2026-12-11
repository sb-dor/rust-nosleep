//! Offline `RedditApi` with built-in sample stories. Used for development without a
//! network, for screenshots, and as a ready-made fake in tests.

use super::{parse, RedditApi};
use crate::error::ApiError;
use crate::models::{Article, FeedPage, Post, SortMode};
use async_trait::async_trait;

const ARTICLE_JSON: &str = include_str!("../../tests/fixtures/article.json");

pub struct DemoRedditApi;

pub fn demo_posts() -> Vec<Post> {
    (1..=25)
        .map(|n| Post {
            id: format!("demo{n}"),
            title: format!("Story #{n}: the thing in the basement"),
            author: format!("writer_{n}"),
            selftext: "It started **last night**. I heard a sound from below.\n\n\
                       - the door was open\n- the light was off\n\n> Do not go down there."
                .into(),
            subreddit: "nosleep".into(),
            permalink: format!("/r/nosleep/comments/demo{n}/x/"),
            score: 5000 / n as i64,
            num_comments: (n % 7) as u32,
            created_utc: 1_700_000_000 - (n as i64) * 3_600,
            ..Post::default()
        })
        .collect()
}

#[async_trait(?Send)]
impl RedditApi for DemoRedditApi {
    async fn fetch_feed(
        &self,
        subreddit: &str,
        _sort: SortMode,
        after: Option<&str>,
        limit: u32,
    ) -> Result<FeedPage, ApiError> {
        if subreddit == "doesnotexist" {
            return Err(ApiError::NotFound);
        }
        let all = demo_posts();
        let start = after
            .and_then(|a| a.strip_prefix("t3_demo"))
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(0);
        let end = (start + limit as usize).min(all.len());
        let posts: Vec<Post> = all[start..end].to_vec();
        let after = (end < all.len()).then(|| format!("t3_demo{end}"));
        Ok(FeedPage { posts, after })
    }

    async fn fetch_article(&self, id: &str) -> Result<Article, ApiError> {
        let mut article = parse::parse_article(ARTICLE_JSON)?;
        if let Some(p) = demo_posts().into_iter().find(|p| p.id == id) {
            article.post = p;
        }
        Ok(article)
    }
}
