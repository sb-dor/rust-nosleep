# Changelog

Format: [Keep a Changelog](https://keepachangelog.com). Versions follow SemVer.

## [Unreleased]

### Added
- Feed (4 sorts, pagination), subreddit search, article with comment tree, bug report form.
- English and Russian UI (typed keys, Russian plurals).
- Local `fake-server` (fake Reddit with request log and error cases).
- Android and iOS-simulator builds; system Back button on Android.

### Security
- `permalink` from the JSON must be a path on reddit.com, otherwise it is replaced.
- Markdown links open in a new tab with `rel="noopener noreferrer"`.

### Changed
- Network failures are typed (timeout / cannot connect / other) and each has its own message.
- A controller action that is cancelled (screen closed mid-request) or panics still ends in `Idle` (`SettleGuard`).
- One `handle` funnel for failed actions (observer first, then the `Error` state, then `Idle`); a panic hook writes unhandled panics to the log.
- `HttpRedditApi::new` returns a `Result` instead of panicking.
- Error messages keep the whole cause chain.
- Relative-time strings moved into the i18n module.
- Toolchain pinned to 1.100.1; release profile strips and uses LTO.
