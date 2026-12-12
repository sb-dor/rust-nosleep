// A command-line tool: printing the request log to stdout is its job.
#![expect(
    clippy::print_stdout,
    reason = "a CLI tool: the request log is its output"
)]
//! A tiny local "Reddit". Same URLs and JSON shape as the real one, so the app's real
//! HTTP client (`HttpRedditApi`) talks to it exactly as it would to Reddit, and you can
//! watch every request in this terminal.
//!
//! Run:  cargo run -p fake-server      (listens on http://127.0.0.1:8787)
//! Env:  FAKE_PORT (8787), FAKE_DELAY_MS (400, makes spinners visible)
//!
//! Special subreddit names to see error handling:
//!   ratelimit -> 429      broken -> 500 with garbage      private/doesnotexist -> 404
//!   slow      -> answers after 3 s
//! Special article id `missing` -> 404.

use axum::extract::{Path, Query, Request};
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use nosleep_core::models::Post;
use nosleep_core::reddit::demo::demo_posts;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const ARTICLE_FIXTURE: &str =
    include_str!("../../../crates/nosleep-core/tests/fixtures/article.json");

fn post_json(p: &Post) -> Value {
    json!({"kind": "t3", "data": {
        "id": p.id, "title": p.title, "author": p.author, "selftext": p.selftext,
        "subreddit": p.subreddit, "permalink": p.permalink, "score": p.score,
        "num_comments": p.num_comments, "created_utc": p.created_utc as f64,
        "over_18": p.over_18, "spoiler": p.spoiler, "stickied": p.stickied,
    }})
}

async fn feed(
    Path((sub, file)): Path<(String, String)>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let sort = file.trim_end_matches(".json");
    if !["new", "top", "controversial", "hot"].contains(&sort) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match sub.as_str() {
        "ratelimit" => return StatusCode::TOO_MANY_REQUESTS.into_response(),
        "broken" => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "<html>oops</html>").into_response()
        }
        "private" | "doesnotexist" => return StatusCode::NOT_FOUND.into_response(),
        "slow" => tokio::time::sleep(Duration::from_secs(3)).await,
        _ => {}
    }
    let limit: usize = q.get("limit").and_then(|l| l.parse().ok()).unwrap_or(25);
    let mut posts = demo_posts();
    // Different sorts return different orders, so you can SEE the sort chips work.
    match sort {
        "top" => posts.sort_by_key(|p| -p.score),
        "hot" => posts.reverse(),
        "controversial" => posts.sort_by_key(|p| p.num_comments),
        _ => {}
    }
    let start = q
        .get("after")
        .and_then(|a| a.strip_prefix("t3_"))
        .and_then(|id| posts.iter().position(|p| p.id == id))
        .map(|i| i + 1)
        .unwrap_or(0);
    let end = (start + limit).min(posts.len());
    let page = &posts[start..end];
    let after = if end < posts.len() {
        Value::from(format!("t3_{}", posts[end - 1].id))
    } else {
        Value::Null
    };
    Json(json!({"kind": "Listing", "data": {
        "after": after, "dist": page.len(), "children": page.iter().map(post_json).collect::<Vec<_>>()
    }}))
    .into_response()
}

async fn article(Path(file): Path<String>) -> Response {
    let id = file.trim_end_matches(".json");
    if id == "missing" {
        return StatusCode::NOT_FOUND.into_response();
    }
    let mut v: Value = serde_json::from_str(ARTICLE_FIXTURE).expect("fixture is valid");
    if let Some(p) = demo_posts().iter().find(|p| p.id == id) {
        v[0]["data"]["children"][0] = post_json(p);
    }
    Json(v).into_response()
}

/// Logs every request and adds CORS headers (so the *web* build can call us too).
async fn log_and_cors(req: Request, next: Next) -> Response {
    let delay: u64 = std::env::var("FAKE_DELAY_MS")
        .ok()
        .and_then(|d| d.parse().ok())
        .unwrap_or(400);
    let line = format!("{} {}", req.method(), req.uri());
    let started = Instant::now();
    tokio::time::sleep(Duration::from_millis(delay)).await;
    let mut resp = next.run(req).await;
    resp.headers_mut().insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    println!(
        "{:<4} {:>5} ms  {}",
        resp.status().as_u16(),
        started.elapsed().as_millis(),
        line
    );
    resp
}

fn app() -> Router {
    Router::new()
        .route("/r/{sub}/{file}", get(feed))
        .route("/comments/{file}", get(article))
        .layer(middleware::from_fn(log_and_cors))
}

#[tokio::main]
async fn main() {
    let app = app();
    let port = std::env::var("FAKE_PORT").unwrap_or_else(|_| "8787".into());
    let addr = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("port is free");
    println!("fake Reddit on http://{addr}  (Ctrl+C to stop)");
    axum::serve(listener, app).await.expect("server runs");
}

#[cfg(test)]
mod tests {
    use super::*;
    use nosleep_core::error::ApiError;
    use nosleep_core::models::SortMode;
    use nosleep_core::reddit::http::HttpRedditApi;
    use nosleep_core::reddit::RedditApi;

    /// Starts the server on a free port and returns the real HTTP client pointed at it.
    async fn client() -> HttpRedditApi {
        std::env::set_var("FAKE_DELAY_MS", "0");
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app()).await.unwrap() });
        HttpRedditApi::new(format!("http://{addr}")).unwrap()
    }

    #[tokio::test]
    async fn real_http_client_reads_feed_with_cursor() {
        let api = client().await;
        let p1 = api
            .fetch_feed("nosleep", SortMode::New, None, 10)
            .await
            .unwrap();
        assert_eq!(p1.posts.len(), 10);
        let cursor = p1.after.clone().expect("more pages");
        let p2 = api
            .fetch_feed("nosleep", SortMode::New, Some(&cursor), 10)
            .await
            .unwrap();
        assert_eq!(p2.posts[0].id, "demo11");
        let p3 = api
            .fetch_feed("nosleep", SortMode::New, p2.after.as_deref(), 10)
            .await
            .unwrap();
        assert_eq!(p3.posts.len(), 5);
        assert_eq!(p3.after, None, "last page has no cursor");
    }

    #[tokio::test]
    async fn sorts_differ() {
        let api = client().await;
        let new = api
            .fetch_feed("nosleep", SortMode::New, None, 3)
            .await
            .unwrap();
        let hot = api
            .fetch_feed("nosleep", SortMode::Hot, None, 3)
            .await
            .unwrap();
        assert_ne!(new.posts[0].id, hot.posts[0].id);
    }

    #[tokio::test]
    async fn article_has_flattened_comments() {
        let api = client().await;
        let a = api.fetch_article("demo3").await.unwrap();
        assert_eq!(a.post.id, "demo3");
        assert_eq!(a.comments.len(), 4);
        assert_eq!(a.hidden_replies, 7);
    }

    #[tokio::test]
    async fn http_statuses_map_to_typed_errors() {
        let api = client().await;
        let feed = |s: &'static str| api.fetch_feed(s, SortMode::New, None, 10);
        assert_eq!(feed("ratelimit").await.unwrap_err(), ApiError::RateLimited);
        assert_eq!(feed("doesnotexist").await.unwrap_err(), ApiError::NotFound);
        assert!(matches!(
            feed("broken").await.unwrap_err(),
            ApiError::Status(500)
        ));
        assert_eq!(
            api.fetch_article("missing").await.unwrap_err(),
            ApiError::NotFound
        );
    }

    #[tokio::test]
    async fn dead_server_is_a_network_error() {
        let api = HttpRedditApi::new("http://127.0.0.1:1").unwrap();
        assert!(matches!(
            api.fetch_feed("nosleep", SortMode::New, None, 10)
                .await
                .unwrap_err(),
            ApiError::Network {
                kind: nosleep_core::error::NetworkFailure::Connect,
                ..
            }
        ));
    }
}
