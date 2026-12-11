//! Turns Reddit JSON into our models. Pure functions, tested on fixtures.
//!
//! The comment tree is flattened with an explicit stack, never recursion: a deep thread
//! must not be able to overflow the stack (in Rust that aborts the process).

use crate::error::{describe, ApiError};
use crate::models::{Article, Comment, FeedPage, Post};
use serde_json::Value;

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}
fn i(v: &Value, key: &str) -> i64 {
    // Reddit sends created_utc as a float (1.7e9), score as an int.
    v.get(key)
        .and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)))
        .unwrap_or(0)
}
fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// A permalink is a path on reddit.com. Anything else (`@evil.tld/x`, `//evil.tld`,
/// a full URL) would let the JSON steer the "Open on Reddit" link to another host.
fn safe_permalink(permalink: String, id: &str) -> String {
    let ok = permalink.starts_with('/')
        && !permalink.starts_with("//")
        && !permalink.contains(['@', '\\', '\n', '\r']);
    if ok {
        permalink
    } else {
        format!("/comments/{id}")
    }
}

fn post_from(data: &Value) -> Post {
    let id = s(data, "id");
    Post {
        permalink: safe_permalink(s(data, "permalink"), &id),
        id,
        title: s(data, "title"),
        author: s(data, "author"),
        selftext: s(data, "selftext"),
        subreddit: s(data, "subreddit"),
        score: i(data, "score"),
        num_comments: i(data, "num_comments").max(0) as u32,
        created_utc: i(data, "created_utc"),
        over_18: b(data, "over_18"),
        spoiler: b(data, "spoiler"),
        stickied: b(data, "stickied"),
    }
}

fn listing_children(listing: &Value) -> Result<&Vec<Value>, ApiError> {
    listing
        .get("data")
        .and_then(|d| d.get("children"))
        .and_then(Value::as_array)
        .ok_or_else(|| ApiError::Malformed("listing has no data.children".into()))
}

/// Parses `GET /r/{sub}/{sort}.json`.
pub fn parse_feed(json: &str) -> Result<FeedPage, ApiError> {
    let root: Value = serde_json::from_str(json).map_err(|e| ApiError::Malformed(describe(&e)))?;
    let children = listing_children(&root)?;
    let posts = children
        .iter()
        .filter(|c| c.get("kind").and_then(Value::as_str) == Some("t3"))
        .filter_map(|c| c.get("data"))
        .map(post_from)
        .filter(|p| !p.id.is_empty())
        .collect();
    let after = root
        .get("data")
        .and_then(|d| d.get("after"))
        .and_then(Value::as_str)
        .filter(|a| !a.is_empty())
        .map(str::to_owned);
    Ok(FeedPage { posts, after })
}

/// Parses `GET /comments/{id}.json` (an array of two listings: the post, the comments).
pub fn parse_article(json: &str) -> Result<Article, ApiError> {
    let root: Value = serde_json::from_str(json).map_err(|e| ApiError::Malformed(describe(&e)))?;
    let parts = root
        .as_array()
        .filter(|a| a.len() >= 2)
        .ok_or_else(|| ApiError::Malformed("article response is not a two-item array".into()))?;

    let post = listing_children(&parts[0])?
        .iter()
        .find(|c| c.get("kind").and_then(Value::as_str) == Some("t3"))
        .and_then(|c| c.get("data"))
        .map(post_from)
        .ok_or(ApiError::NotFound)?;

    let (comments, hidden_replies) = flatten_comments(listing_children(&parts[1])?);
    Ok(Article {
        post,
        comments,
        hidden_replies,
    })
}

/// Depth-first, in Reddit's order, with an explicit stack.
/// "more" stubs are not expanded; their `count` is summed so the UI can say
/// "N more replies on Reddit".
pub fn flatten_comments(top: &[Value]) -> (Vec<Comment>, u32) {
    let mut out = Vec::new();
    let mut hidden: u32 = 0;
    // Stack holds (node, depth); push children reversed so the first reply pops first.
    let mut stack: Vec<(&Value, u32)> = top.iter().rev().map(|n| (n, 0)).collect();
    while let Some((node, depth)) = stack.pop() {
        match node.get("kind").and_then(Value::as_str) {
            Some("t1") => {
                let Some(data) = node.get("data") else {
                    continue;
                };
                // Without an id the row has no stable key; skip it like an id-less post.
                if s(data, "id").is_empty() {
                    continue;
                }
                out.push(Comment {
                    id: s(data, "id"),
                    author: s(data, "author"),
                    body: s(data, "body"),
                    score: i(data, "score"),
                    created_utc: i(data, "created_utc"),
                    depth,
                    stickied: b(data, "stickied"),
                    locked: b(data, "locked"),
                });
                // `replies` is "" when there are none, a listing otherwise.
                if let Some(kids) = data
                    .get("replies")
                    .and_then(|r| r.get("data"))
                    .and_then(|d| d.get("children"))
                    .and_then(Value::as_array)
                {
                    stack.extend(kids.iter().rev().map(|k| (k, depth + 1)));
                }
            }
            Some("more") => {
                let count = node.get("data").map(|d| i(d, "count")).unwrap_or(0).max(0) as u32;
                hidden = hidden.saturating_add(count);
            }
            _ => {}
        }
    }
    (out, hidden)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = include_str!("../../tests/fixtures/feed.json");
    const ARTICLE: &str = include_str!("../../tests/fixtures/article.json");

    #[test]
    fn feed_parses_posts_and_cursor() {
        let page = parse_feed(FEED).unwrap();
        assert_eq!(page.posts.len(), 2);
        assert_eq!(page.posts[0].id, "abc123");
        assert_eq!(page.posts[0].title, "I heard it & it heard me");
        assert_eq!(page.posts[0].num_comments, 12);
        assert_eq!(page.posts[0].created_utc, 1_700_000_000);
        assert_eq!(page.after.as_deref(), Some("t3_def456"));
    }

    #[test]
    fn feed_without_cursor_is_the_end() {
        let json = r#"{"kind":"Listing","data":{"after":null,"children":[]}}"#;
        let page = parse_feed(json).unwrap();
        assert!(page.posts.is_empty());
        assert_eq!(page.after, None);
    }

    #[test]
    fn feed_rejects_garbage() {
        assert!(matches!(
            parse_feed("not json"),
            Err(ApiError::Malformed(_))
        ));
        assert!(matches!(parse_feed("{}"), Err(ApiError::Malformed(_))));
    }

    #[test]
    fn article_flattens_in_order_with_depth() {
        let a = parse_article(ARTICLE).unwrap();
        assert_eq!(a.post.id, "abc123");
        let shape: Vec<(&str, u32)> = a
            .comments
            .iter()
            .map(|c| (c.id.as_str(), c.depth))
            .collect();
        assert_eq!(shape, vec![("c1", 0), ("c2", 1), ("c3", 2), ("c4", 0)]);
        assert!(a.comments[0].stickied);
        assert!(a.comments[3].locked);
        assert_eq!(a.hidden_replies, 7);
    }

    #[test]
    fn article_needs_two_listings() {
        assert!(matches!(parse_article("[]"), Err(ApiError::Malformed(_))));
        assert!(matches!(parse_article("{}"), Err(ApiError::Malformed(_))));
    }

    #[test]
    fn deep_thread_does_not_overflow() {
        // Build 5_000 nested "replies" by hand as Values (no JSON parsing, which would
        // hit serde_json's recursion limit) and flatten them.
        use serde_json::{Map, Value};
        let obj = |pairs: Vec<(&str, Value)>| {
            Value::Object(
                pairs
                    .into_iter()
                    .map(|(k, v)| (k.to_owned(), v))
                    .collect::<Map<_, _>>(),
            )
        };
        let mut node = obj(vec![
            ("kind", Value::from("t1")),
            (
                "data",
                obj(vec![
                    ("id", Value::from("leaf")),
                    ("replies", Value::from("")),
                ]),
            ),
        ]);
        for n in 0..5_000 {
            let replies = obj(vec![(
                "data",
                obj(vec![("children", Value::Array(vec![node]))]),
            )]);
            node = obj(vec![
                ("kind", Value::from("t1")),
                (
                    "data",
                    obj(vec![
                        ("id", Value::from(format!("n{n}"))),
                        ("replies", replies),
                    ]),
                ),
            ]);
        }
        let top = vec![node];
        let (flat, _) = flatten_comments(&top);
        assert_eq!(flat.len(), 5_001);
        assert_eq!(flat.last().unwrap().depth, 5_000);
        // Dropping a 5_000-deep Value would recurse, so leak it on purpose in this test.
        std::mem::forget(top);
    }

    #[test]
    fn foreign_permalinks_are_replaced() {
        for bad in [
            "@evil.tld/x",
            "//evil.tld/x",
            "https://evil.tld/x",
            "/a\\b",
            "",
        ] {
            let json = format!(
                r#"{{"data":{{"children":[{{"kind":"t3","data":{{"id":"abc","permalink":{bad:?}}}}}]}}}}"#
            );
            let page = parse_feed(&json).unwrap();
            assert_eq!(page.posts[0].permalink, "/comments/abc", "{bad}");
        }
        let ok = r#"{"data":{"children":[{"kind":"t3","data":{"id":"abc","permalink":"/r/nosleep/comments/abc/x/"}}]}}"#;
        assert_eq!(
            parse_feed(ok).unwrap().posts[0].permalink,
            "/r/nosleep/comments/abc/x/"
        );
    }

    #[test]
    fn comments_without_id_are_skipped() {
        let nodes: Vec<Value> = serde_json::from_str(
            r#"[{"kind":"t1","data":{"body":"no id"}},{"kind":"t1","data":{"id":"c1","body":"ok"}}]"#,
        )
        .unwrap();
        let (flat, _) = flatten_comments(&nodes);
        assert_eq!(flat.len(), 1);
        assert_eq!(flat[0].id, "c1");
    }
}
