use crate::app::{ArticleSig, Route, Ui};
use crate::feed_pane::LangToggle;
use dioxus::prelude::*;
use nosleep_core::dependencies::Dependencies;
use nosleep_core::i18n::{Key, Lang};
use nosleep_core::markdown::to_safe_html;
use nosleep_core::models::Comment;
use nosleep_core::time_ago::time_ago;

/// Comments deeper than this are drawn at the same indent (a phone has no room).
const MAX_VISUAL_DEPTH: u32 = 6;
const INDENT_PX: u32 = 14;

#[component]
pub fn StoryView(id: String) -> Element {
    let deps = use_context::<Dependencies>();
    let lang: Lang = (use_context::<Ui>().lang)();
    let ArticleSig(state) = use_context::<ArticleSig>();

    // (Re)load whenever the id in the address changes.
    use_effect(use_reactive!(|id| {
        let deps = deps.clone();
        spawn(async move { deps.article.load(&id).await });
    }));

    let deps = use_context::<Dependencies>();
    let st = state.read().clone();
    let data = st.data().clone();
    let ready = data.id == id;
    let retry_id = id.clone();
    let now = deps.clock.now_utc();

    rsx! {
        article { class: "article",
            nav { class: "article-nav",
                Link { class: "icon-btn back", to: Route::Home {}, "← {lang.t(Key::Back)}" }
                LangToggle {}
            }
            if !ready || (data.article.is_none() && data.error.is_none()) {
                div { class: "spinner", role: "status", "aria-label": "{lang.t(Key::Loading)}" }
            } else if let Some(error) = &data.error {
                div { class: "state-box",
                    h2 { "{lang.t(Key::ErrorTitle)}" }
                    p { "{lang.error_text(error)}" }
                    button { class: "btn",
                        onclick: move |_| {
                            let deps = deps.clone();
                            let id = retry_id.clone();
                            spawn(async move { deps.article.load(&id).await });
                        },
                        "{lang.t(Key::TryAgain)}" }
                }
            } else if let Some(a) = &data.article {
                h1 { "{a.post.title}" }
                div { class: "meta",
                    span { class: "author", "u/{a.post.author}" }
                    span { "{time_ago(lang, now, a.post.created_utc)}" }
                    span { "▲ {a.post.score}" }
                    span { "{lang.comments_count(a.post.num_comments)}" }
                }
                div { class: "prose", dangerous_inner_html: "{to_safe_html(&a.post.selftext)}" }
                a { class: "btn secondary", target: "_blank", rel: "noopener noreferrer",
                    href: "https://www.reddit.com{a.post.permalink}", "{lang.t(Key::OpenOnReddit)} ↗" }
                section { class: "comments",
                    h2 { "{lang.comments_count(a.post.num_comments)}" }
                    if a.comments.is_empty() && a.hidden_replies == 0 {
                        p { class: "hint", "{lang.t(Key::NoComments)}" }
                    }
                    for c in a.comments.iter() {
                        CommentRow { key: "{c.id}", comment: c.clone(), lang, now }
                    }
                    if a.hidden_replies > 0 {
                        p { class: "more", "{lang.more_replies(a.hidden_replies)}" }
                    }
                }
            }
        }
    }
}

#[component]
fn CommentRow(comment: Comment, lang: Lang, now: i64) -> Element {
    let indent = comment.depth.min(MAX_VISUAL_DEPTH) * INDENT_PX;
    let class = match (comment.stickied, comment.locked) {
        (true, _) => "comment stickied",
        (false, true) => "comment locked",
        _ => "comment",
    };
    rsx! {
        div { class: "{class}", style: "margin-left: {indent}px",
            div { class: "meta",
                span { class: "author", "u/{comment.author}" }
                span { "{time_ago(lang, now, comment.created_utc)}" }
                span { "▲ {comment.score}" }
                if comment.stickied { span { class: "badge", "{lang.t(Key::Pinned)}" } }
                if comment.locked { span { class: "badge", "{lang.t(Key::Locked)}" } }
            }
            div { class: "prose", dangerous_inner_html: "{to_safe_html(&comment.body)}" }
        }
    }
}
