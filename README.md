# NoSleep (Rust)

Reader for Reddit's r/nosleep (and any other subreddit), rewritten from the Flutter app
in Rust with [Dioxus](https://dioxuslabs.com). One codebase: web, desktop, Android, iOS.

* Full explanation of how everything works: [doc.md](doc.md) (Русский) · [doc_en.md](doc_en.md) (English)
* Guided tour of the code for a Flutter developer (Русский): [docs/WALKTHROUGH.md](docs/WALKTHROUGH.md)
* Plan and decisions: [docs/PLAN.md](docs/PLAN.md)

```bash
just web-demo     # browser, built-in sample stories, no network
just desktop      # native window, real Reddit
just check        # fmt + clippy + tests + wasm check
```
