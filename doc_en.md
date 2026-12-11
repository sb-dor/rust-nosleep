# NoSleep in Rust: how everything works

This document explains the whole project: what it is, how to run it, how data travels from Reddit to the screen, what every file is for and why it is written the way it is. It assumes you know Flutter/Dart but are new to Rust, so there is a Flutter comparison almost everywhere.

Русская версия: [doc.md](doc.md).

---

## 1. What it is

A reader for Reddit stories (the default subreddit is `r/nosleep`). It is a Rust rewrite of the Flutter app `sb-dor/nosleep`. Features:

- a feed of posts, 10 per page, loading more as you scroll (infinite list);
- 4 sort modes: Newest, Top rated, Controversial, Hot;
- "search" means typing a subreddit name: 3+ characters, 1 second debounce; fewer than 3 characters falls back to `nosleep`;
- an article screen: the story text (Markdown) and the comment tree with indentation; a pinned comment has a green stripe, a locked one a red stripe; the author is orange;
- a "Report a bug" form that opens a pre-filled GitHub issue;
- English and Russian (toggle in the header);
- three layouts: phone (under 600 px), tablet (600–1023, two-column cards), desktop (1024+, 350 px feed on the left, article on the right).

One codebase builds for web, desktop, Android and iOS. Right now **the web build was exercised in a browser; the desktop window builds and starts without panics but its appearance was not inspected**; Android and iOS have not been built (see section 12).

---

## 2. How to run it

You need Rust (`rustup`) and, once:

```bash
cargo install dioxus-cli --version 0.7.10 --locked   # the dx command
cargo install just                                   # optional, handy commands
rustup target add wasm32-unknown-unknown             # for the web build
```

Commands (from the project root):

```bash
just web-demo   # browser, built-in sample stories, no network needed
just desktop    # app window, real Reddit
just check      # formatting + clippy + tests + web build check
cargo test --workspace   # tests only
```

Without `just` the same is: `cd apps/nosleep && NOSLEEP_DEMO=1 dx serve --platform web`.

**Important: web and real Reddit.** A browser forbids a page from reading another domain's responses (CORS), which is why the Flutter version ended up needing its own proxy. It is the same here: a web build talking to real Reddit needs a proxy whose address is set at build time: `NOSLEEP_API_BASE=https://your-proxy dx serve ...`. Desktop and mobile apps are not subject to CORS and call Reddit directly. Demo mode (`NOSLEEP_DEMO=1`) never touches the network so you can see everything offline.

Build-time settings (the equivalent of `--dart-define`), read in `apps/nosleep/src/main.rs`:

| Variable | What it does | Default |
|---|---|---|
| `NOSLEEP_API_BASE` | address of Reddit or of your proxy | `https://www.reddit.com` |
| `NOSLEEP_DEMO` | any value turns demo mode on | off |
| `NOSLEEP_ISSUES_REPO` | `owner/repo` that bug reports go to | `sb-dor/rust-nosleep` |


### A local "fake Reddit": see the real requests

Unlike `NOSLEEP_DEMO` (which uses no network at all), the `apps/fake-server` crate is a small HTTP server on your computer with Reddit's URLs and JSON shape. The app uses the **same** `HttpRedditApi` as with real Reddit, so you see real requests.

```bash
just fake-server   # terminal 1: server on http://127.0.0.1:8787, prints EVERY request
just web-fake      # terminal 2: the app in the browser, pointed at that server
```

The server terminal prints lines like `200   402 ms  GET /r/nosleep/new.json?limit=10&raw_json=1`: status, time, method and the address with the `after` cursor. Scroll the feed, change the sort, search, open articles and watch them turn into requests. Responses are deliberately delayed 400 ms (`FAKE_DELAY_MS`) so spinners are visible.

To see error handling, type special names in the search box: `ratelimit` (429), `broken` (500 with garbage), `private` or `doesnotexist` (404), `slow` (answers after 3 s). Sorts return different orders, and the server sends CORS headers so the web build works too.

For verification the crate has tests where the real `HttpRedditApi` calls this server over HTTP (`cargo test -p fake-server`).

---

## 3. The big picture

```
rust-nosleep/
├── Cargo.toml              workspace: list of crates and shared versions
├── crates/
│   ├── nosleep-core/       CORE: all the logic, knows NOTHING about the UI
│   └── nosleep-ui/         UI on Dioxus: the only crate that knows the GUI toolkit
├── apps/
│   └── nosleep/            APP: wires everything together and picks the platform
├── docs/                   the plan (PLAN.md) and rule digests (research/)
├── justfile                commands
└── .github/workflows/      CI checks
```

A **crate** in Rust is roughly a Dart `package`. A workspace is like a monorepo of several packages built together that share one `Cargo.lock` (the `pubspec.lock` equivalent).

The main idea: **logic and UI are separate**. So:

- `nosleep-core` is tested with plain tests, no window or browser (36 tests run in hundredths of a second);
- tomorrow you can replace Dioxus with another UI (or a native one, like Discord) without touching the logic;
- the compiler guards the boundary: `nosleep-core/Cargo.toml` has no UI library at all, so none can be imported by mistake.

Dependencies point one way only:

```
apps/nosleep ──► nosleep-ui ──► nosleep-core
      └─────────────────────────────▲
```

`nosleep-ui` sees controllers and models from the core. Technically it could reach repositories and the HTTP client too (everything is `pub`), but by the FAgent rules the UI only calls controllers.

---

## 4. The data path: from Reddit to the screen

Take app start-up, step by step:

1. `apps/nosleep/src/main.rs::main()` calls `nosleep_ui::run(build_dependencies)`.
2. `build_dependencies()` creates the real parts: `HttpRedditApi` (or `DemoRedditApi` in demo mode), the `SystemClock`, the settings. They are packed into one `Dependencies` struct (section 5, `dependencies.rs`).
3. Dioxus starts the `App` component (`crates/nosleep-ui/src/app.rs`). It:
   - creates `Dependencies`;
   - subscribes to the controllers **once** and copies their states into signals (`Signal`, like `ValueNotifier`/`setState`);
   - starts the first feed load, `feed.load("nosleep", New)`.
4. `FeedController::load` (core) sets state `Processing` and asks the repository for page one.
5. `FeedRepositoryImpl` calls `RedditApi::fetch_feed` (a trait, i.e. an interface).
6. `HttpRedditApi::fetch_feed` builds the URL `…/r/nosleep/new.json?limit=10&raw_json=1`, sends the request (`reqwest`), checks the status code (429 → `RateLimited`, 404 → `NotFound`, …) and passes the text to `parse_feed`.
7. `parse_feed` turns the JSON into our `Post` models plus the `after` cursor ("what to load next").
8. The controller receives the page, puts the posts into state `Successful`, then `Idle`.
9. Every state change calls the listener from step 3, which writes the state into a signal, and Dioxus redraws `FeedPane`.

This is exactly the FAgent chain: **widget → controller → repository → client**. Each layer only knows the next one.

---

## 5. The core (`crates/nosleep-core`), file by file

### `models.rs`: our own models
`Post`, `Comment`, `Article` (post + flat list of comments), `FeedPage` (posts + `after` cursor), `SortMode` (4 sorts; `as_path()` is the URL fragment). These are not raw JSON: they are the types the rest of the code relies on.

### `error.rs`: errors
In Dart errors are exceptions (`throw`). In Rust a function that can fail returns `Result<Value, Error>`, and the caller must handle both branches or the code does not compile. Ours:

- `ApiError`: `Network`, `RateLimited` (429), `NotFound` (404/403/410), `Status(code)`, `Malformed` (the response is not what we expected);
- `AppError`: a wrapper kept in controller states;
- `AppError::is_expected()`: **the one place** that decides whether an error is expected. Expected ones (no network, 404, 429, 5xx) are only logged. Unexpected ones (`Malformed`, an unforeseen 4xx) would later also go to a crash-reporting service.

Foreign error types (`reqwest::Error`, `serde_json::Error`) never leave: they are converted to `ApiError` at the boundary.

### `reddit/`: everything network
- `mod.rs`: the `RedditApi` trait with two methods, `fetch_feed(...)` and `fetch_article(id)`. **A trait is an interface** (like a Dart `abstract class`). Because of it, controllers work with both the real network and a fake in tests.
- `http.rs`: `HttpRedditApi`, the `reqwest` implementation. It builds URLs (`feed_url`, `article_url`), validates the subreddit/post names (letters, digits, `_` only, otherwise `NotFound`: nobody can inject `../` or `?` into the path), adds `raw_json=1` (so Reddit does not turn `&` into `&amp;`). On native it sets a `User-Agent` and a 20 s timeout; browsers forbid that, so on the web it is skipped.
- `parse.rs`: JSON to models. The subtle parts:
  - `created_utc` arrives as a float (`1700000000.0`): we accept both integer and float;
  - the article response is an array of two listings (the post and the comments);
  - the comment tree is **flattened without recursion**: an explicit stack and a `depth` field. In Rust, overflowing the call stack kills the process and a reply chain can be very deep, so there is no recursion. The test `deep_thread_does_not_overflow` checks 5000 levels;
  - "load more" stubs (`kind: "more"`) are not expanded but their `count` is summed: the UI shows "N more replies on Reddit".
- `demo.rs`: `DemoRedditApi` with 25 made-up stories. For offline development and screenshots. Pages of 10, cursors like `t3_demo10`.

### `state.rs`: the "state cell"
`StateCell<S>` holds the current state and a list of listeners. `set(new)` stores it and tells every listener; `get()` returns a copy; `subscribe(listener)` adds one. A minimal `ChangeNotifier`. It uses `Rc` and `RefCell` rather than thread-safe types because the UI is single-threaded (section 10).

`observe(error)` is the error "observer": it writes to the log (`tracing`), at warn level for expected errors and error level for unexpected ones.

### `feed/` and `article/`: features
Each has three parts, as the rules require:

- `data.rs`: the **repository** = trait + implementation (`FeedRepository` / `FeedRepositoryImpl`). Stateless; gets `RedditApi` through its constructor.
- `controller.rs`: the **controller** (section 6).
- `mod.rs`: exposes only the controller, the state and the repository.

### `search.rs`
Pure search rules, no timers:
- `effective_subreddit(text)`: trims, drops a leading `r/` or `/r/`; fewer than 3 characters or illegal characters yield `nosleep`;
- `StaleGuard`: hands out "tickets". Only the latest is current; a late answer to old input checks `is_current(ticket)` and is silently dropped;
- constants `DEBOUNCE_MS = 1000`, `MIN_QUERY_LEN = 3`.
The timer itself (wait one second) lives in the UI because timers are platform specific.

### `bug_report.rs`
The bug form as data: `BugReportDraft` (title, description, label), `validate()` returns **all** errors at once (`TitleEmpty`, `TitleTooShort`, `TitleTooLong`, `DescriptionEmpty`), `issue_url()` builds `https://github.com/<repo>/issues/new?title=…&body=…&labels=…` with correct encoding. A line like `NoSleep 0.1.0 (web)` is appended to the body. There is no controller: nothing is asynchronous and there is no network (the rules say synchronous things get no controller).

**Why the app does not file the issue itself.** The Flutter version sent it with a GitHub token baked into the build, and anything baked into an app can be extracted by anyone. Here there is no token: the user goes to GitHub and presses the button from their own account.

### `markdown.rs`: safe Markdown
Reddit text is written by strangers, so it is **untrusted**. Naively converting Markdown to HTML is dangerous: the library passes raw HTML and `javascript:` links through. `to_safe_html` therefore:
1. turns raw HTML (`<script>`, `<img onerror=…>`) into plain text;
2. keeps only `http://`, `https://`, `mailto:` links and replaces the rest with `#`;
3. replaces images with their alt text.
The tests exercise real attacks. The result is safe for `dangerous_inner_html`.

Also here: `plain_text()` (Markdown to plain text for the card preview) and `truncate_graphemes()` (cut to N **visible characters**, not bytes: an emoji like 👨‍👩‍👧 is 7 code points but one character and must not be cut in half).

### `i18n.rs`: localization
- `Lang { En, Ru }`.
- `Key`: an enum of every UI string. `lang.t(Key::TryAgain)` returns the translation.
- The `match` over keys is **exhaustive**: add a key and forget the Russian text and the project does not build. In Flutter a missing `.arb` key shows up later.
- Plurals: `plural_ru` (1 комментарий, 2 комментария, 5 комментариев, 11 комментариев, 21 комментарий…), `comments_count`, `more_replies`.
- `error_text(&AppError)`: **the one** function that turns any error into text for a person.
- Difference from the plan: `PLAN.md` said `fluent-templates`. For ~35 strings typed keys are simpler and safer; Fluent can come later if the string count grows.

### `time_ago.rs`
"5m ago", "3 ч назад". The current time comes through the `Clock` trait (tests supply a fixed one); `SystemClock` uses `web-time` (plain `std::time` panics in the browser).

### `dependencies.rs`: DI
`Dependencies`: one immutable struct with the controllers, the clock and the settings, built once at start-up. No globals and no DI library (FAgent's "pure DI" rule).

---

## 6. Controllers: the main idea from the FAgent rules

### Four states
Every action goes through the same four states and **each carries the data**, so the screen never loses what it is showing:

```rust
pub enum FeedState {
    Idle(FeedData),                       // nothing is happening
    Processing(FeedData),                 // loading
    Successful(FeedData),                 // loaded
    Error { data: FeedData, error: AppError }, // failed
}
```

Order: `Processing` → `Successful` (or `Error`) → `Idle`. An error is a "moment", not a "place": `Idle` follows it. If the error must stay on screen (the first load failed) it lives **in the data** (`FeedData.error`) and is shown in place of the list with a retry button.

`FeedData` holds: subreddit, sort, posts, the `after` cursor, the `has_more` flag, `error` (first load failed), `page_error` (a later page failed) and `loaded` (to tell "empty" from "not loaded yet").

### The queue
A controller has one queue (`futures::lock::Mutex`): `load` and `paginate` never run at the same time, and a later call waits its turn instead of being lost.

### Pagination (`FeedController::paginate`)
The most fragile part, so it is built strictly:

1. **The cursor lives in the state**, not in a controller field. A failed page therefore cannot advance the cursor and leave a hole in the list.
2. **Double guard.** The first runs before queuing: no next page, queue nothing. The second runs after getting the turn: compare the cursor we were called for with the current one. If while we waited the previous call already loaded that page, we return. This protects against a burst of scroll events: without it, three quick events would load three pages. Test: `two_queued_paginates_fetch_one_page`.
3. **A failed page does not wipe the list.** A bug in the Flutter version: an error on the next page replaced the whole list with the error. Here the list and cursor stay, `page_error` is added and a "Try again" appears at the bottom.
4. **`has_more` comes from Reddit's cursor** (`after == null` means the end) rather than "the page was short" as in the original rules: Reddit gives an exact signal, no guessing.
5. Duplicates by `id` are skipped (Reddit can repeat a post across pages when new posts appear on top).

`load` always starts from clean data (resets the list) and takes the filter (subreddit, sort) **as parameters of every call**: the controller has no "current query" fields.

### Controller tests
Instead of the real network there is a hand-written fake, `FakeRepo`: it answers from a script and records which cursors it was asked for. The tests check state order, keeping the list on error, de-duplication, exactly one load for a double call, and so on. To make two calls really overlap, the fake returns "not ready yet" once (`yield_now`).

---

## 7. The UI (`crates/nosleep-ui`)

[Dioxus](https://dioxuslabs.com): HTML/CSS for markup, Rust for logic. Components are functions returning `rsx! { ... }` (like JSX). Screen state lives in **signals** (`use_signal`): write a value and everything that reads it redraws.

### Files
- `lib.rs`: `run(build)` remembers the function that creates `Dependencies` and starts Dioxus.
- `app.rs`: the root `App`, routes, the `Shell` layout.
- `feed_pane.rs`: the header (title, language, "Report a bug", search, sort chips) and the card list.
- `article_view.rs`: the article screen and a comment row.
- `report_view.rs`: the bug-report form.
- `timer.rs`: "wait N ms"; `gloo-timers` in the browser, `tokio` elsewhere.
- `assets/main.css`: **all** of the theme and layouts.

### Routes (`app.rs`)
```
/              Home    (on desktop: "Select a story to read")
/story/:id     Story   (article)
/report        Report  (bug report)
```
All three sit inside the shared `Shell` layout, so **the feed exists as a single instance**: navigation does not reload it. A link like `/story/abc` opens directly (and the feed still loads; the Flutter version had a bug where the list stayed empty).

### How responsiveness works
One markup, and CSS media queries (`main.css`) decide the layout:

- **Phone** (default): the feed fills the screen. When an article is open (`.shell.detail-open`) it is drawn **on top** of the feed (`position: fixed`). The feed is not destroyed, it sits under the article, so "Back" keeps the scroll position.
- **Tablet** (≥ 600 px): same, but cards in 2 columns.
- **Desktop** (≥ 1024 px): two columns, 350 px feed on the left, article on the right; the Back button is hidden.

### How controller states reach the screen
Once, in `App`: a signal is created per state (`feed_sig`, `article_sig`) and listeners are attached to the controllers to write the new state into the signal. Other components take the signal from context (`use_context`). There is **exactly one** subscription: subscribing in every component would pile up listeners.

### What `FeedPane` does
- **Search**: on each keystroke it takes a ticket from `StaleGuard`, waits 1 s, and only if the ticket is still the latest and the subreddit changed does it call `feed.load`. Typing `doesnotexist` then quickly `creepy` loads only `creepy`.
- **Infinite scroll**: on `onscroll` it computes how much is left to the bottom; under 400 px it calls `feed.paginate()`. Extra calls are safe (section 6). The "Load more" button duplicates auto-loading.
- It shows one of: first-load error + "Try again" / spinner / "No Stories Found" / the list with a footer (spinner, page error, button).

### The article screen
- On open (and when `id` changes) it calls `article.load(id)`; while the state holds someone else's article (`data.id != id`) it shows a spinner instead of flashing the old one.
- Title, meta line, body through `to_safe_html`, an "Open on Reddit" button, comments. A comment is indented by `depth * 14 px`, capped at 6 levels (a phone has no room). `stickied` gives a green stripe, `locked` a red one.

### The bug-report form
Three fields and "Continue on GitHub". It is a plain `<a href>` whose address is recomputed on every keystroke; while the form is invalid the link points at `#` and the click is cancelled. Errors appear only after the first attempt and are localized through `form_error_text`.

### Theme
Colours and sizes are CSS variables in `:root` at the top of `main.css` (`--accent: #d41132`, `--bg: #0a0505`, …). The remaining rules contain no literal values, which is the "no colour literals in views" rule. Dark only, as in the original.

---

## 8. The app (`apps/nosleep`)

The only place where concrete implementations are assembled. `main.rs`:

1. picks `DemoRedditApi` or `HttpRedditApi` from environment variables;
2. creates `Dependencies`;
3. calls `nosleep_ui::run`.

`Cargo.toml` holds the **platform features**: `web`, `desktop`, `mobile`. `Dioxus.toml` holds `dx` settings (for the web, `index_on_404` so direct links such as `/story/abc` do not 404).

---

## 9. How the FAgent rules became Rust

Digests of all 19 rule files are in `docs/research/`. Summary of what was applied:

| Rule (Dart/Flutter) | What was done in Rust |
|---|---|
| 4 states idle/processing/successful/error, all with data | `enum FeedState` / `ArticleState` |
| `handle(...)`: error goes to the observer, then to state, `done` gives `idle` | the body of `load`/`paginate`: `match` on the result, `observe(&error)`, then `Idle` |
| Queue: Sequential for loads, Droppable for mutations | `futures::lock::Mutex` (Sequential); Droppable not needed (no network mutations) |
| Pagination cursor in state, double `hasMore` guard | `FeedData.after`, check before and after the queue |
| Repository = interface + Impl, stateless | traits `FeedRepository`/`ArticleRepository` + `*Impl` |
| Pure DI, `Dependencies`, no statics | `dependencies.rs` |
| Never swallow errors, type them; one "error to text" function | `thiserror` enums, `Lang::error_text` |
| Expected/unexpected errors | `AppError::is_expected()` |
| Do not skip layers, UI does not know repositories | crate boundaries |
| Theme in one place, no literals | CSS variables |
| One localization mechanism, pluralization | `i18n.rs` |
| No secrets in the client | bug report without a token |
| Untrusted input | safe Markdown, subreddit-name validation |
| Tests through states, no network | `FakeRepo`, `DemoRedditApi`, JSON fixtures |
| Comment tree without recursion | `flatten_comments` with a stack |

Dropped as **not applicable** to Rust: everything Flutter-specific (slivers, `RepaintBoundary`, `ThemeExtension`, `freezed`, code generation, `Isolate`; in Rust `derive` replaces `freezed`, and threads/tasks work differently).

---

## 10. Rust things you will meet in the code

- **`Rc<dyn Trait>`**: a "smart pointer" to something implementing an interface. `Rc` counts references (like a shared owner; in Dart everything is a reference anyway). We use `Rc`, not `Arc`, because the UI runs on **one thread**, both in the browser (WebAssembly) and on a window's main thread. It is simpler and faster.
- **`#[async_trait(?Send)]`**: async methods in traits. `?Send` means "the future may not be thread-safe", which is needed for `Rc`.
- **`async`/`await`**: like Dart, but "lazy": an `async fn` does nothing until awaited or handed to `spawn`.
- **`Result` and `?`**: a returned error instead of `throw`.
- **`match`**: like `switch`, but the compiler demands every variant. Adding a variant to an enum breaks the build wherever it is not handled (which is the point).
- **Ownership and borrowing** (`&`, `move`, `clone`): a value belongs to exactly one place at a time. `clone()` makes a copy; for `Rc` and `Signal` it is cheap (only the reference is copied).
- **`#[derive(...)]`**: the compiler writes `Clone`, `PartialEq`, `Debug` for you. `freezed` does the same in Flutter, just without generating files.
- **`cfg(target_arch = "wasm32")`**: "this code is for the web only". `timer.rs` and the `User-Agent` use it.
- **`pub`**: visibility. Without `pub` an item is visible only inside its module.

---

## 11. Tests and checks

`cargo test --workspace` runs 36 core tests:

| Area | What is checked |
|---|---|
| `reddit/parse` | parsing the feed and article from sample files (`tests/fixtures/*.json`), comment depth and order, "more" stubs, garbage input, 5000 nesting levels |
| `reddit/http` | URLs, cursor, `raw_json`, rejecting dangerous names |
| `feed/controller` | state order, first-load error, loading by cursor, page error without losing the list, duplicates, double `paginate`, reset on `load` |
| `article/controller` | success and failure that keeps the `id` for retry |
| `search` | short/invalid input, `r/` prefixes, tickets |
| `bug_report` | all form errors at once, URL encoding |
| `markdown` | `<script>`, `javascript:`, `data:`, images, preview, emoji truncation |
| `i18n` | Russian plurals, a text for every error |
| `time_ago` | interval boundaries, clocks "from the future" |

Besides tests: `cargo clippy -- -D warnings` (a linter with zero complaints), `cargo fmt --check`, `cargo check --target wasm32-unknown-unknown` (the web build compiles). `just check` and GitHub Actions (`.github/workflows/ci.yml`) run all of these.

**Checked by hand in a browser** (demo mode): layouts at 1280/800/375 px; the feed, opening an article, "Back" keeping the scroll position; infinite scroll 10 → 20 → 25 and the end; search with debounce and discarding stale input; the "subreddit not found" error and its retry button; switching to Russian; the bug form (errors, the resulting link).

---

## 12. What is not done, and risks (honestly)

1. **Real Reddit was not tested.** The development environment could not reach `reddit.com`. The code follows Reddit's response format and parsing is verified against samples, but unauthenticated access (Reddit may have restricted it by 2026) must be checked on your machine: `just desktop`. If Reddit requires a login, OAuth or your own server will be needed.
2. **The web build needs a proxy** (see section 2). There is no proxy in this repository yet.
3. **Android: built and run on an emulator** (arm64, Android 13): feed, article, the Back gesture, requests to the local `fake-server` via `10.0.2.2`. Not tried on a real phone or in a release build. **iOS simulator:** built and run (iPhone 17 Pro, iOS 26.5, demo data): feed, article, Back, switching to Russian. Command `just ios-demo` (do not pass `--device`, or dx builds for a real iPhone); if the app does not start by itself: `xcrun simctl launch booted com.example.Nosleep`. A real iPhone was not tried. Commands: `just android-fake` (with `just fake-server`) or `just android-demo`. Needs the Android SDK, NDK 27 and `JAVA_HOME` (Android Studio's JBR works).
   - **A bug found and fixed:** the Android system Back button closed the app instead of returning from an article to the feed. Cause: on mobile the router keeps its history in memory, while `WryActivity` only goes back through WebView history. Fix in `crates/nosleep-ui/src/android_back.rs`: while an article is open an entry is added to the WebView history, and the `popstate` event returns to the feed. On the feed Back closes the app, as it should. Verified over 4 cycles in a row and with the in-app Back button.
   - Dioxus lesson: on Android keep the `eval(...)` handle alive until it answers, and install the listener each time an article opens, not once at start-up.
4. **Desktop was launched but not inspected visually.** The window built (`dx serve --platform desktop`, demo mode) and the process ran for a minute with no panics; I did not look at its appearance, only at the browser build.
5. **Dioxus 0.7 (pre-1.0):** the API may change; versions are pinned in `Cargo.lock`.
6. **No list virtualization:** the feed and comments are drawn in full. Fine for hundreds of comments, but thousands need virtualization.
7. **The language choice is not saved** between runs and not detected from the system (`Lang::from_tag` is ready, wiring it up remains).
8. **Missing:** bookmarks, a light theme, Google Play updates, notifications (stubs or unfinished in the original), crash reporting (Crashlytics in the original; there is no ready one for Rust, decide later).
9. **Layout and look** were made from the original's description and screenshots; pixel-level similarity was not checked.

### Flutter-version bugs fixed
- developer button visible to everyone in release: there is no developer screen here;
- a deep link did not load the feed: here the feed always loads;
- a pagination error wiped the list: here the list stays;
- "more" comment stubs were silently lost: here "N more replies" is shown;
- HTML entities and Markdown printed raw: `raw_json=1` and Markdown rendering;
- a "HALL OF FAME" badge on every post: not ported;
- `hasMore` from "short page": now from the cursor;
- a GitHub token in the build: no token.

---

## 13. What to do next (suggested order)

1. Run `just desktop` on your machine and confirm real Reddit answers; if not, decide what is needed (proxy, OAuth).
2. Build a small proxy for the web (and verify CORS).
3. Build on an Android emulator and an iPhone simulator; look at scrolling and fonts.
4. Persist the language and detect it from the system.
5. Bookmarks (SQLite) if wanted; a light theme; app icons and release builds.
6. Decide whether crash reporting is needed.

Detailed plan and the reasoning behind the technology choices: [docs/PLAN.md](docs/PLAN.md). FAgent rule digests with Rust equivalents: [docs/research/](docs/research/).

---

## Appendix A. Mini-course: Rust for a Flutter developer

Section 10 above gives a short list. Here is the same in more depth: "what it is in Flutter" and "where it is in our project".

### A.1. Who is who (glossary)

| Rust | Flutter/Dart analogue | Example in the project |
|---|---|---|
| **crate** | package | `nosleep-core`, `nosleep-ui`, `nosleep` |
| **workspace** | a monorepo of several packages | the root `Cargo.toml` |
| **Cargo** | `flutter pub` + `dart` + build in one | `cargo test`, `cargo build` |
| `Cargo.toml` | `pubspec.yaml` | in the root and in every crate |
| `Cargo.lock` | `pubspec.lock` | in the root, committed to git |
| crates.io | pub.dev | where `serde`, `reqwest` come from |
| **module** (`mod`) | a file/library inside a package | `feed/controller.rs` |
| `pub` | no leading `_` (public) | `pub fn load` |
| **trait** | `abstract class` / interface | `RedditApi`, `FeedRepository` |
| `impl Trait for Type` | `class Type implements Trait` | `impl RedditApi for HttpRedditApi` |
| **struct** | a class with fields (no inheritance) | `Post`, `FeedData` |
| **enum** with data | `sealed class` + subclasses (`freezed`) | `FeedState`, `ApiError` |
| `match` | `switch` that checks every variant | `lang.error_text` |
| `Option<T>` | `T?` | `after: Option<String>` |
| `Result<T, E>` | a value or `throw` in one type | every repository method |
| `Vec<T>` | `List<T>` | `posts: Vec<Post>` |
| `String` / `&str` | `String` (owning / a "view" of someone else's) | `&str` parameters |
| `#[derive(...)]` | `freezed`/`equatable` without generated files | `#[derive(Clone, PartialEq)]` |
| `Rc<T>` | a shared reference (in Dart everything is by reference already) | `Rc<FeedController>` |
| `RefCell<T>` | a mutable field behind a "gate" | inside `StateCell` |
| `Signal<T>` (Dioxus) | `ValueNotifier<T>` + redraw | `use_signal` |
| `#[component] fn` | `StatelessWidget` / `build` | `PostCard`, `FeedPane` |
| `rsx! { ... }` | the widget tree in `build` | everywhere in `nosleep-ui` |
| `use_context` | `InheritedWidget` / `Provider.of` | `use_context::<Dependencies>()` |
| `spawn(async { ... })` | start a `Future` without waiting | loading from event handlers |

### A.2. How the project is organised differently

**A file is a module.** In Flutter you import a file. In Rust a file becomes part of the module tree, and `lib.rs` lists it with `pub mod feed;`. If you do not declare the `mod`, the file does not exist for the compiler even if it sits next to the others. That is why `lib.rs` of `nosleep-core` lists every module: it is the crate's "table of contents".

**A folder with `mod.rs`.** A `feed/` folder containing `mod.rs` is one module `feed` with sub-files `controller.rs` and `data.rs`. `mod.rs` decides what to expose (`pub use`). `feed/` and `article/` are built this way.

**No path imports.** Instead of `import 'package:...'` you write `use nosleep_core::feed::FeedController;`. `crate::` means "from the root of this crate", `super::` means "from the parent module".

### A.3. Tests: inside the file

In Dart tests live in `test/`. In Rust unit tests are written **at the end of the same file**:

```rust
#[cfg(test)]
mod tests {
    use super::*;     // pull in everything above, even private items

    #[test]
    fn short_input_means_default() {
        assert_eq!(effective_subreddit("ab"), "nosleep");
    }
}
```

- `#[cfg(test)]`: the block is compiled only for `cargo test` and never ends up in the shipped app;
- `#[test]`: this function is a test; it fails if it panics (a failed `assert_eq!`);
- the upside: the test sits next to the code where you can see it, and it can check private functions.

The second kind: a `tests/` folder next to `src/`. Those are integration tests and see only what is public. Ours holds only JSON samples (`tests/fixtures/`) that the tests in `src/` read.

Run: `cargo test --workspace` (all crates) or `cargo test -p nosleep-core feed` (only tests whose name contains `feed`).

### A.4. Async

`async fn` and `await` work as in Dart, with two differences:

1. **Laziness.** Calling an `async fn` starts nothing; it returns a "future" (a `Future` analogue) that somebody must run. Either you `.await` it inside another `async fn`, or you hand it to `spawn(...)` (what the click handlers in `nosleep-ui` do).
2. **You need an "executor"** (runtime). Dart has one built in; Rust makes you pick. Ours is Dioxus (in the browser) and `tokio` (on desktop). The core has no executor at all: it only describes actions, which is why it also builds for the browser.

In the core's tests `futures::executor::block_on(...)` plays the executor: "run this future right here and wait".

### A.5. Ownership: the one genuinely new thing

In Dart one object can be held in ten places at once. In Rust a value has **one owner**; to give someone else access you must:

- **lend it**: `&value` (read) or `&mut value` (change). While it is lent, strict rules apply and the compiler checks them;
- **hand it over (`move`)**: the value goes away and you no longer have it;
- **copy it (`.clone()`)**: make a duplicate;
- **share ownership (`Rc`)**: several owners, the value lives while at least one remains. That is why the code is full of `.clone()` on `Rc` and `Signal`: it is a cheap "one more reference", not a copy of the data.

When the compiler complains about a "borrowed value" or "moved value" it is almost always this. Rust's messages are detailed and usually suggest the fix.

### A.6. How to read the project: an order for a beginner

1. `crates/nosleep-core/src/models.rs`: what data we have at all (like model classes).
2. `error.rs`: what can go wrong.
3. `reddit/mod.rs` (the trait) and `reddit/demo.rs`: what an "interface" is, and the simplest implementation.
4. `feed/controller.rs`: the heart of the project. Read it top to bottom; the tests at the bottom show how the controller behaves.
5. `search.rs`, `bug_report.rs`: small self-contained modules with tests.
6. `crates/nosleep-ui/src/app.rs`, then `feed_pane.rs`: how controller state reaches the screen.
7. `apps/nosleep/src/main.rs`: how everything is wired together.

### A.7. Cargo commands you will use

| Command | What it does | In Flutter |
|---|---|---|
| `cargo build` | build | `flutter build` |
| `cargo run` | build and run (for non-UI programs) | `dart run` |
| `cargo test` | run tests | `flutter test` |
| `cargo fmt` | format code | `dart format` |
| `cargo clippy` | linter | `flutter analyze` |
| `cargo check` | verify it compiles without building (fast) | no equivalent |
| `cargo add name` | add a dependency | `flutter pub add` |
| `cargo update` | update versions in `Cargo.lock` | `flutter pub upgrade` |
| `dx serve` | Dioxus dev server with hot reload | `flutter run` |
