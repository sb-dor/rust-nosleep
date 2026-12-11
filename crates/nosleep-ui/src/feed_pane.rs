use crate::app::{FeedSig, Route, Ui};
use crate::timer::sleep_ms;
use dioxus::prelude::*;
use nosleep_core::dependencies::Dependencies;
use nosleep_core::i18n::{Key, Lang};
use nosleep_core::markdown::{plain_text, truncate_graphemes};
use nosleep_core::models::{Post, SortMode};
use nosleep_core::search::{effective_subreddit, StaleGuard, DEBOUNCE_MS};
use std::rc::Rc;

#[component]
pub fn FeedPane() -> Element {
    let deps = use_context::<Dependencies>();
    let ui = use_context::<Ui>();
    let FeedSig(state) = use_context::<FeedSig>();
    let route = use_route::<Route>();
    let lang = (ui.lang)();
    let guard = use_hook(|| Rc::new(StaleGuard::default()));
    let mut query = use_signal(String::new);

    // Search: 1 s debounce; a slow answer to old input never reaches the screen.
    let on_search = {
        let deps = deps.clone();
        let guard = guard.clone();
        move |e: FormEvent| {
            let text = e.value();
            query.set(text.clone());
            let ticket = guard.next();
            let (deps, guard) = (deps.clone(), guard.clone());
            let (mut subreddit, sort) = (ui.subreddit, ui.sort);
            spawn(async move {
                sleep_ms(DEBOUNCE_MS).await;
                if !guard.is_current(ticket) {
                    return;
                }
                let sub = effective_subreddit(&text);
                if sub == subreddit() {
                    return;
                }
                subreddit.set(sub.clone());
                deps.feed.load(&sub, sort()).await;
            });
        }
    };

    let reload = {
        let deps = deps.clone();
        move |sort: SortMode| {
            let deps = deps.clone();
            let (subreddit, mut sort_sig) = (ui.subreddit, ui.sort);
            sort_sig.set(sort);
            spawn(async move { deps.feed.load(&subreddit(), sort).await });
        }
    };

    let paginate = {
        let deps = deps.clone();
        move || {
            let deps = deps.clone();
            spawn(async move { deps.feed.paginate().await });
        }
    };

    let st = state.read().clone();
    let data = st.data().clone();
    let processing = st.is_processing();
    let active_id = match &route {
        Route::Story { id } => id.clone(),
        _ => String::new(),
    };
    let now = deps.clock.now_utc();
    let current_sort = (ui.sort)();
    let (retry_page, more_page) = (paginate.clone(), paginate.clone());

    rsx! {
        section { class: "feed-pane",
            header { class: "topbar",
                div { class: "topbar-row",
                    span { class: "brand", "{lang.t(Key::AppTitle)}" }
                    LangToggle {}
                    Link { class: "icon-btn", to: Route::Report {}, "{lang.t(Key::ReportBug)}" }
                }
                input {
                    class: "search", r#type: "search", value: "{query}",
                    placeholder: "{lang.t(Key::SearchHint)}",
                    "aria-label": "{lang.t(Key::SearchHint)}",
                    oninput: on_search,
                }
                div { class: "chips",
                    for s in SortMode::ALL {
                        button {
                            key: "{s.as_path()}",
                            class: if s == current_sort { "chip active" } else { "chip" },
                            onclick: { let reload = reload.clone(); move |_| reload(s) },
                            "{lang.sort_name(s)}"
                        }
                    }
                }
            }
            div {
                class: "feed-list",
                onscroll: move |e| {
                    let d = e.data();
                    let remaining = f64::from(d.scroll_height()) - d.scroll_top() - f64::from(d.client_height());
                    if remaining < 400.0 {
                        paginate();
                    }
                },
                if let Some(error) = &data.error {
                    // First load failed: the error replaces the list, with a retry.
                    div { class: "state-box",
                        h2 { "{lang.t(Key::ErrorTitle)}" }
                        p { "{lang.error_text(error)}" }
                        button { class: "btn", onclick: { let reload = reload.clone(); move |_| reload(current_sort) },
                            "{lang.t(Key::TryAgain)}" }
                    }
                } else if data.posts.is_empty() && (processing || !data.loaded) {
                    div { class: "spinner", role: "status", "aria-label": "{lang.t(Key::Loading)}" }
                } else if data.posts.is_empty() {
                    div { class: "state-box",
                        h2 { "{lang.t(Key::NoStories)}" }
                        p { "{lang.t(Key::NoStoriesHint)}" }
                    }
                } else {
                    for post in data.posts.iter() {
                        PostCard { key: "{post.id}", post: post.clone(), lang, now, active: post.id == active_id }
                    }
                    div { class: "list-footer",
                        if let Some(error) = &data.page_error {
                            p { "{lang.error_text(error)}" }
                            button { class: "btn secondary", onclick: move |_| retry_page(), "{lang.t(Key::TryAgain)}" }
                        } else if processing {
                            div { class: "spinner", role: "status", "aria-label": "{lang.t(Key::Loading)}" }
                        } else if data.has_more {
                            button { class: "btn secondary", onclick: move |_| more_page(), "{lang.t(Key::LoadMore)}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PostCard(post: Post, lang: Lang, now: i64, active: bool) -> Element {
    let preview = truncate_graphemes(&plain_text(&post.selftext), 140);
    let class = if active { "card active" } else { "card" };
    let ago = nosleep_core::time_ago::time_ago(lang, now, post.created_utc);
    rsx! {
        Link { class: "{class}", to: Route::Story { id: post.id.clone() },
            h3 { "{post.title}" }
            div {
                if post.over_18 { span { class: "badge", "{lang.t(Key::Nsfw)}" } }
                if post.spoiler { span { class: "badge", "{lang.t(Key::Spoiler)}" } }
                if post.stickied { span { class: "badge", "{lang.t(Key::Pinned)}" } }
            }
            div { class: "meta",
                span { class: "author", "u/{post.author}" }
                span { "{ago}" }
                span { "▲ {post.score}" }
                span { "{lang.comments_count(post.num_comments)}" }
            }
            if !preview.is_empty() { p { "{preview}" } }
        }
    }
}

#[component]
pub fn LangToggle() -> Element {
    let mut lang = use_context::<Ui>().lang;
    let next = match lang() {
        Lang::En => Lang::Ru,
        Lang::Ru => Lang::En,
    };
    rsx! {
        button { class: "icon-btn", title: "{lang().t(Key::Language)}", onclick: move |_| lang.set(next),
            "{next.native_name()}" }
    }
}
