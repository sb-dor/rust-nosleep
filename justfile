# Common tasks. Install: `cargo install just`.
default:
    @just --list

# Format, lint, test: the same checks CI runs.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo check -p nosleep --target wasm32-unknown-unknown

test:
    cargo test --workspace

# Web dev server with built-in sample stories (no network needed).
web-demo:
    cd apps/nosleep && NOSLEEP_DEMO=1 dx serve --platform web

# Web dev server against real Reddit (needs NOSLEEP_API_BASE pointing at a CORS proxy).
web:
    cd apps/nosleep && dx serve --platform web

# Desktop window (talks to Reddit directly, no CORS there).
desktop:
    cd apps/nosleep && dx serve --platform desktop --no-default-features --features desktop

desktop-demo:
    cd apps/nosleep && NOSLEEP_DEMO=1 dx serve --platform desktop --no-default-features --features desktop
