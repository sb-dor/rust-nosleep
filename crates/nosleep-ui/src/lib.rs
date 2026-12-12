//! Dioxus UI. The only crate that knows the GUI toolkit. It talks to the core only
//! through controllers and models (`Dependencies`), never to a repository or HTTP.

// The Routable derive emits an "unreachable call" lint in generated code.
#[cfg(target_os = "android")]
mod android_back;
#[expect(
    unreachable_code,
    reason = "the Routable derive emits an unreachable call"
)]
mod app;
mod article_view;
mod feed_pane;
mod report_view;
mod timer;

use nosleep_core::dependencies::Dependencies;
use std::sync::OnceLock;

static BUILDER: OnceLock<fn() -> Dependencies> = OnceLock::new();

/// Starts the app. `build` creates the dependencies once, on the UI thread.
pub fn run(build: fn() -> Dependencies) {
    install_panic_hook();
    // `set` fails only if `run` is called twice; the first builder stays, which is fine.
    let _ = BUILDER.set(build);
    dioxus::launch(app::App);
}

pub(crate) fn build_dependencies() -> Dependencies {
    // Invariant: `run` stores the builder before `dioxus::launch` can render anything.
    (BUILDER.get().expect("run() sets the builder"))()
}

/// Last-resort catch-all (the rules' `FlutterError.onError` / `PlatformDispatcher.onError`):
/// anything that panics is written to the log with its location, then the previous hook
/// still runs (the default message, or Dioxus's own). Installed once, before anything else.
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(panic = %info, "unhandled panic");
        previous(info);
    }));
}
