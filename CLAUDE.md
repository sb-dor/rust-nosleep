# Instructions for AI agents (and a quick map for people)

- Layout: `crates/nosleep-core` (no GUI, no tokio of its own), `crates/nosleep-ui` (Dioxus, the only crate that knows the GUI), `apps/nosleep` (binary, wires dependencies), `apps/fake-server` (local fake Reddit). Read `doc_en.md` first; `docs/PLAN.md` has the decisions.
- Rules the code follows (digests in `docs/research/`): four-state controllers (Idle/Processing/Successful/Error, every state carries data), one queue per controller, cursor in state, typed errors with one `is_expected`, typed i18n keys, safe Markdown, no secrets in the client, pure constructor injection.
- Before finishing: `just check` (fmt, clippy `-D warnings`, tests, wasm check, all with `--locked`).
- No `unwrap()` outside tests; no `println!` outside `fake-server`; JSON from the network is untrusted (validate before use).
- Small commits. Never push unless asked.
