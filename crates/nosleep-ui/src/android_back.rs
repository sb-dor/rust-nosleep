//! Android system Back button.
//!
//! The Android WebView host (`WryActivity`) goes back only while the WebView has browser
//! history (`canGoBack`). Dioxus keeps the router history in memory on mobile, so the
//! WebView has none and Back would close the app. While a detail screen is open we push
//! one browser-history entry; Back then pops it (a `popstate` event) and we navigate to
//! the feed. At the feed there is no entry, so Back leaves the app as users expect.
//!
//! The `popstate` listener is (re)installed every time a detail screen opens, not once at
//! start-up: a listener installed early was lost when the page reloaded right after launch
//! (Back then closed the app). The `eval` handle is also kept alive until the script
//! answers; a handle dropped right away did not run its script on Android. Both were
//! found by testing on the emulator.

use crate::app::Route;
use dioxus::document::eval;
use dioxus::prelude::*;

const OPEN_DETAIL_JS: &str = r#"
    if (window.__nsPop) window.removeEventListener('popstate', window.__nsPop);
    window.__nsIgnorePop = 0;
    window.__nsPop = () => {
        if (window.__nsIgnorePop > 0) { window.__nsIgnorePop--; return; }
        dioxus.send('back');
    };
    window.addEventListener('popstate', window.__nsPop);
    history.pushState({ns: 1}, '');
    dioxus.send('ready');
"#;

pub fn use_android_back(detail_open: bool) {
    let nav = use_navigator();
    let mut pushed = use_signal(|| false);
    let mut listener = use_signal(|| None::<dioxus::core::Task>);

    // `use_reactive!` re-runs the effect when `detail_open` changes; a plain captured bool
    // would stay frozen at its first value.
    use_effect(use_reactive!(|detail_open| {
        let is_pushed = *pushed.peek();
        if detail_open && !is_pushed {
            pushed.set(true);
            let mut ev = eval(OPEN_DETAIL_JS);
            let task = spawn(async move {
                while let Ok(msg) = ev.recv::<String>().await {
                    if msg == "back" {
                        pushed.set(false);
                        nav.replace(Route::Home {});
                        break;
                    }
                }
            });
            if let Some(old) = listener.replace(Some(task)) {
                old.cancel();
            }
        } else if !detail_open && is_pushed {
            // Left the detail screen with the in-app button: drop our entry silently.
            pushed.set(false);
            if let Some(old) = listener.take() {
                old.cancel();
            }
            let mut ev = eval("window.__nsIgnorePop++; history.back(); dioxus.send('ok');");
            spawn(async move {
                // Only waiting for the script to finish; its answer ("ok") carries no data.
                let _ = ev.recv::<String>().await;
            });
        }
    }));
}
