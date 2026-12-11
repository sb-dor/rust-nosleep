//! The only place that wires concrete implementations together (pure DI) and picks the
//! platform. Configuration comes from build-time env vars (the Rust form of
//! `--dart-define`):
//!
//! * `NOSLEEP_API_BASE`  base URL of Reddit or of your proxy (default https://www.reddit.com)
//! * `NOSLEEP_DEMO=1`    use built-in sample stories, no network
//! * `NOSLEEP_ISSUES_REPO` `owner/name` for bug reports (default sb-dor/rust-nosleep)

use nosleep_core::dependencies::{AppConfig, Dependencies};
use nosleep_core::reddit::demo::DemoRedditApi;
use nosleep_core::reddit::http::{HttpRedditApi, DEFAULT_BASE_URL};
use nosleep_core::reddit::RedditApi;
use nosleep_core::time_ago::SystemClock;
use std::rc::Rc;

fn platform() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "web"
    } else if cfg!(any(target_os = "android", target_os = "ios")) {
        "mobile"
    } else {
        "desktop"
    }
}

fn build_dependencies() -> Dependencies {
    let api: Rc<dyn RedditApi> = if option_env!("NOSLEEP_DEMO").is_some() {
        Rc::new(DemoRedditApi)
    } else {
        // Composition root: if the HTTP client cannot even be built there is nothing to
        // show, so failing fast here (with the cause) is the honest option.
        Rc::new(
            HttpRedditApi::new(option_env!("NOSLEEP_API_BASE").unwrap_or(DEFAULT_BASE_URL))
                .unwrap_or_else(|e| panic!("cannot start the HTTP client: {e}")),
        )
    };
    Dependencies::new(
        api,
        Rc::new(SystemClock),
        AppConfig {
            issues_repo: option_env!("NOSLEEP_ISSUES_REPO")
                .unwrap_or("sb-dor/rust-nosleep")
                .into(),
            app_info: format!("NoSleep {} ({})", env!("CARGO_PKG_VERSION"), platform()),
        },
    )
}

fn main() {
    nosleep_ui::run(build_dependencies);
}
