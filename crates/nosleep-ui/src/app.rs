use crate::article_view::StoryView;
use crate::feed_pane::FeedPane;
use crate::report_view::ReportView;
use dioxus::prelude::*;
use nosleep_core::article::ArticleState;
use nosleep_core::dependencies::Dependencies;
use nosleep_core::feed::FeedState;
use nosleep_core::i18n::{Key, Lang};
use nosleep_core::models::SortMode;
use nosleep_core::search::DEFAULT_SUBREDDIT;

const CSS: &str = include_str!("../assets/main.css");

/// Screen-level state shared by panes. (Ephemeral UI state: no controller.)
#[derive(Clone, Copy)]
pub struct Ui {
    pub lang: Signal<Lang>,
    pub subreddit: Signal<String>,
    pub sort: Signal<SortMode>,
}

/// Controller states mirrored into signals once, at the root.
#[derive(Clone, Copy)]
pub struct FeedSig(pub Signal<FeedState>);
#[derive(Clone, Copy)]
pub struct ArticleSig(pub Signal<ArticleState>);

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/story/:id")]
        Story { id: String },
        #[route("/report")]
        Report {},
}

#[component]
pub fn App() -> Element {
    let deps = use_hook(crate::build_dependencies);
    use_context_provider(|| deps.clone());

    let ui = Ui {
        lang: use_signal(Lang::default),
        subreddit: use_signal(|| DEFAULT_SUBREDDIT.to_owned()),
        sort: use_signal(SortMode::default),
    };
    use_context_provider(|| ui);

    // Mirror controller states into signals. Subscribed exactly once, here.
    let feed_sig = use_signal(|| deps.feed.state());
    let article_sig = use_signal(|| deps.article.state());
    use_hook({
        let deps: Dependencies = deps.clone();
        move || {
            let (f, a) = (feed_sig, article_sig);
            // Signals are Copy; the listener is `Fn`, so copy again inside.
            deps.feed.subscribe(move |s| {
                let mut f = f;
                f.set(s.clone());
            });
            deps.article.subscribe(move |s| {
                let mut a = a;
                a.set(s.clone());
            });
            // Start loading at once; the screen never waits for a controller.
            let feed = deps.feed.clone();
            spawn(async move { feed.load(DEFAULT_SUBREDDIT, SortMode::default()).await });
        }
    });
    use_context_provider(|| FeedSig(feed_sig));
    use_context_provider(|| ArticleSig(article_sig));

    rsx! {
        style { dangerous_inner_html: CSS }
        Router::<Route> {}
    }
}

/// Layout: feed pane + detail outlet. CSS decides what is visible per width:
/// phone/tablet show the article as a full-screen layer over the feed (feed keeps its
/// scroll position underneath), desktop shows both side by side.
#[component]
fn Shell() -> Element {
    let route = use_route::<Route>();
    let detail_open = !matches!(route, Route::Home {});
    let class = if detail_open {
        "shell detail-open"
    } else {
        "shell"
    };
    #[cfg(target_os = "android")]
    crate::android_back::use_android_back(detail_open);
    rsx! {
        div { class: "{class}",
            FeedPane {}
            main { class: "detail-pane", Outlet::<Route> {} }
        }
    }
}

#[component]
fn Home() -> Element {
    let lang = (use_context::<Ui>().lang)();
    rsx! { div { class: "empty-detail", "{lang.t(Key::SelectStory)}" } }
}

#[component]
fn Story(id: String) -> Element {
    rsx! { StoryView { id } }
}

#[component]
fn Report() -> Element {
    rsx! { ReportView {} }
}
