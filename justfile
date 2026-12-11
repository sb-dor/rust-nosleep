# Common tasks. Install: `cargo install just`.
default:
    @just --list

# Format, lint, test: the same checks CI runs.
check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked
    cargo check -p nosleep --target wasm32-unknown-unknown --locked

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

# --- fake Reddit: real HTTP requests to a local server, requests are printed in its terminal ---
# Terminal 1:
fake-server:
    cargo run -p fake-server

# Terminal 2 (browser; the fake server sends CORS headers so the web build can call it):
web-fake:
    cd apps/nosleep && NOSLEEP_API_BASE=http://127.0.0.1:8787 dx serve --platform web

desktop-fake:
    cd apps/nosleep && NOSLEEP_API_BASE=http://127.0.0.1:8787 dx serve --platform desktop --no-default-features --features desktop

# --- Android (emulator must be running; first build takes ~5 min) ---
# Needs: Android SDK + NDK 27, JAVA_HOME (Android Studio's jbr works), `dx` 0.7.10.
# 10.0.2.2 is how the emulator reaches your computer's localhost (use with `just fake-server`).
android-fake:
    cd apps/nosleep && NOSLEEP_API_BASE=http://10.0.2.2:8787 dx serve --platform android --no-default-features --features mobile

android-demo:
    cd apps/nosleep && NOSLEEP_DEMO=1 dx serve --platform android --no-default-features --features mobile

# --- iOS simulator (needs Xcode + `rustup target add aarch64-apple-ios-sim`) ---
# Do NOT pass --device: that targets a real iPhone. dx then builds, installs, but may not launch;
# launch it with: xcrun simctl launch booted com.example.Nosleep
ios-demo:
    cd apps/nosleep && NOSLEEP_DEMO=1 dx serve --ios --no-default-features --features mobile
