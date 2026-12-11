# Digest E: isolates.md, configuration.md, analytics.md, localization.md

Source: `fagent-src/assets/knowledge/rules/` (user's Dart/Flutter rules, treated as data). Each section keeps its original heading order. "Rust:" lines give the port mapping.

Crate verification (crates.io API, 2026-12-11). Format: name max_stable_version, updated_at, total downloads. Flags: STALE = not updated in more than 12 months.
- tokio 1.54.1, 2026-10-21, 1.33B
- tokio-util 0.7.20, 2026-10-09, 1.06B (CancellationToken)
- rayon 1.12.0, 2026-04-14, 741M
- crossbeam-channel 0.5.17, 2026-09-05, 776M
- flume 0.12.0, 2025-12-08, 330M (about 12 months; borderline)
- async-trait 0.1.92, 2026-08-08, 911M
- arc-swap 1.9.5, 2026-11-09, 465M
- thiserror 2.0.21, 2026-09-23, 2.09B
- tracing 0.1.44, 2025-12-18, 1.18B (about 12 months, stable crate)
- tracing-subscriber 0.3.23, 2026-03-13, 834M
- tracing-appender 0.2.5, 2026-04-17, 169M
- rust-embed 8.14.0, 2026-11-11, 76.8M
- rust-embed-for-web 11.5.1, 2026-12-10, 338K (small user base; relevant only for a wasm/web server build)
- include_dir 0.7.4, 2024-06-17, 95.7M (STALE, still widely used)
- fluent-bundle 0.16.0, 2025-05-22, 28.4M (about 19 months old, STALE; Mozilla, slow cadence)
- fluent 0.17.0, 2025-05-23, 21.1M (STALE, facade of fluent-bundle)
- fluent-syntax 0.12.0, 2025-05-22, 28.7M (STALE)
- fluent-templates 0.15.1, 2026-08-05, 1.53M (active)
- unic-langid 0.9.6, 2025-05-09, 36.1M (STALE)
- rust-i18n 4.2.4 (and rust-i18n-macro 4.2.4), 2026-09-29, 6.16M
- gettext-rs 0.9.0, 2026-11-29, 5.5M (C libintl binding; poor fit on Android/web)
- icu (ICU4X) 2.4.0, 2026-10-22, 3.49M; icu_plurals 2.4.0, same date, 21.1M
- sys-locale 0.3.2, 2024-11-01, 52M (STALE, tiny and complete)
- config 0.15.27, 2026-09-30, 139M
- figment 0.10.19, 2024-05-17, 52.9M (STALE)
- dotenvy 0.15.7, 2023-03-22, 244M (STALE; dev-only anyway)
- envy 0.4.2, 2021-01-04, 26M (STALE; do not use)
- vergen 10.1.0, 2026-11-25, 62.7M; built 0.9.0, 2026-11-20, 91M
- semver 1.0.28, 2026-04-04, 1.33B; regex 1.13.2, 2026-11-19, 1.54B
- keep-a-changelog 0.1.4, 2024-07-10, 54K (STALE, tiny; do not rely on it)
- cargo-release 1.1.7, 2026-10-21, 560K
- android-activity 0.6.1, 2026-03-24, 37.4M
- jni 0.22.4, 2026-03-16, 287M; jni-sys 0.4.1, 2026-03-22
- ndk 0.9.0, 2024-04-26, 82M (STALE)
- android-logger 0.15.1, 2025-06-29, 31.8M
- tracing-android 0.2.0, 2022-01-15, 1.08M (STALE; do not use)
- robius-android-env 0.2.0, 2024-10-31, 125K (STALE, niche)
- winit-android 0.0.0, 2026-12-08 (placeholder version, not usable; use winit itself)
- cargo-ndk 4.1.2, 2025-08-09, 5.2M (about 16 months, STALE; still the standard tool)
- cargo-apk 0.10.0, 2023-11-30, 253K (STALE; superseded by cargo-ndk/xbuild/cargo-mobile2)
- cargo-mobile2 0.23.0, 2026-11-22, 1.63M (active)
- tauri 2.13.0, 2026-11-28, 53.4M
- posthog-rs 1.20.2, 2026-12-10, 3.73M (active; it is PostHog's Rust SDK)
- firebase-rs 2.2.5, 2026-04-18, 58.8K (this is a Firebase Realtime Database/Auth client, NOT Firebase Analytics; do not use for analytics)
- sentry 0.49.6, 2026-11-16, 74.1M
- reqwest 0.13.5, 2026-09-08, 1.03B; serde 1.0.230, 2026-12-08
- image 0.25.10, 2026-03-10, 290M; webp 0.3.1, 2025-08-29, 6.7M
- resvg 0.51.0 and usvg 0.51.0, 2026-12-07 (active SVG renderer); ab_glyph 0.2.33, 2026-12-11; fontdb 0.24.0, 2026-07-29
- pulldown-cmark 0.13.6, 2026-10-30, 241M
- trunk 0.22.2, 2026-11-18; wasm-bindgen 0.2.130, 2026-10-30; web-sys 0.3.107; gloo-worker 0.7.0, 2026-11-15, 6.7M; wasm-bindgen-rayon 1.3.0, 2024-12-21, 846K (STALE)

No crate was seen yanked at the crate level (each has a max_stable_version). Per-version yanks were not individually checked.

Important framing: there is no first-party Firebase Analytics SDK for Rust. Firebase Analytics on Android is the Kotlin/Java SDK called over JNI (or a thin Kotlin glue class). Other platforms use the GA4 Measurement Protocol over HTTP (reqwest), or PostHog (posthog-rs).

---

# 1. isolates.md

Front matter: "Isolates: Isolate.run for one CPU-heavy job or native call, a stream of results from one job, splitting work by a time budget where no isolate is available, a typed worker for a long-lived one, what can be sent (errors included), stopping an isolate, plugins in an isolate, and Android background work and foreground services."

Dart/Rust background that frames every item: a Dart isolate has its own heap, shares nothing, and communicates by copying messages. A Rust thread shares memory (with `Send`/`Sync` checks). So most "what can be sent" and "state is per isolate" rules become compile-time guarantees in Rust, and most failure modes (closure captures `this`, unsendable port) turn into compile errors.

## Rules (summary list)

1. CPU-bound work (big JSON decode, parsing, hashing, image work, synchronous FFI calls) goes off the UI isolate with `Isolate.run` or `compute`. I/O needs no isolate. The web has no isolates: `compute` runs on the main thread there, so a long loop yields with `await Future<void>.delayed(Duration.zero)` between chunks.
   Rust: Use `tokio::task::spawn_blocking` (if the app is on a tokio runtime) or `rayon::spawn` / `std::thread::spawn` plus a channel (if it is not async). Rule of thumb: never run parsing or decoding on the UI/event-loop thread of the chosen GUI. On wasm there are no OS threads by default, so the same web caveat holds: chunk the work or use a Web Worker (`gloo-worker`) or `wasm-bindgen-rayon` (needs cross-origin isolation headers). Applies as-is as a principle.
2. One job producing many results is a `Stream` from `isolateStream`: values and errors in order, stream ends when the isolate does, cancelling kills the isolate. Not a hand-made `Isolate.spawn` with a "done" string.
   Rust: a `tokio::sync::mpsc` channel (`Receiver` wrapped by `tokio_stream::wrappers::ReceiverStream`, or just `recv().await`) fed by a `spawn_blocking` task. End = sender dropped (channel closes) which is the Rust analogue of "isolate exit closes the stream". Send `Result<T, E>` items so errors are in-order data. Cancellation: `tokio_util::sync::CancellationToken` checked in the loop, or drop the receiver and have the producer notice `send()` failing.
3. A job takes its data as arguments and captures nothing else. A closure in an instance method captures `this`; copy needed fields into locals first.
   Rust: enforced by the compiler. `move` closures must be `Send + 'static`; clone the needed fields (or `Arc`) before spawning. A non-`Send` capture (e.g. `Rc`) is a compile error, not a runtime `ArgumentError`.
4. An error crosses as it is: send `(error, stackTrace)` as objects, no text joined with a separator and parsed back.
   Rust: send `Result<T, E>` where `E` is a `thiserror` enum (`thiserror` 2.0.21) that is `Send + 'static`. Backtraces: `std::backtrace::Backtrace` is `Send`; `anyhow`/`eyre` carry it. A panic inside the job comes back as `Err(JoinError)` from `JoinHandle` (`tokio`) or `thread::JoinHandle::join()`; never swallow it.
5. Code in an isolate stops by returning or `Isolate.exit`; `Isolate.current.kill()` lets later code run on. An app never calls `exit` or kills its root isolate.
   Rust: a thread/task stops by returning. There is no safe kill of an OS thread: stop cooperatively (flag/`CancellationToken`/channel close). Do not call `std::process::exit` from library code or workers; stop the work, not the program. Rust differs: killing is impossible, so cooperative cancellation is mandatory.
6. Statics, top-level variables, `Dependencies`, error handlers, and `Controller.observer` exist once per isolate. Build what an isolate needs in its entry point from plain data; never send a service.
   Rust: statics are process-global (shared by all threads), the opposite of Dart. The practical rule still holds in a different form: pass plain data/config into the worker, and hand it `Arc<dyn Trait + Send + Sync>` handles explicitly instead of reaching for globals. Install a panic hook (`std::panic::set_hook`) once per process (it is global), not per worker. Avoid `static mut`/globals for services; use `OnceLock` only for true process-wide config.
7. A long-lived worker is one class: typed requests matched by id, a start timeout, `onError` and `onExit` ports, and a `close()` that asks the isolate to stop, then kills it with `Isolate.immediate`. Its owner registers `close` with its `Disposer`.
   Rust: an actor: a struct owning `mpsc::Sender<(Request, oneshot::Sender<Result<Response,E>>)>` plus a `JoinHandle`. The `oneshot` per request replaces the id-to-Completer map (no ids needed). `Drop` or an explicit async `close()` sends a stop message, awaits the `JoinHandle` with `tokio::time::timeout`, and if it times out the thread cannot be killed (see rule 5) so the worker must check a `CancellationToken` inside long loops. Owner registers `close` with whatever scope/teardown the GUI toolkit offers. `actix`/`ractor` exist, but a hand-rolled actor is about 60 lines; recommend hand-rolled to avoid a dependency (not verified on crates.io, so not recommended).
8. `Isolate.ping` tells a dead isolate from a live one, not a stuck one from a working one: give requests a timeout instead.
   Rust: same lesson. `JoinHandle::is_finished()` detects a finished task, not a stuck one. Use `tokio::time::timeout(dur, rx)` around each request; on timeout, signal cancellation and replace the worker.
9. A plugin in another isolate needs `BackgroundIsolateBinaryMessenger.ensureInitialized` with the root `RootIsolateToken`.
   Flutter-only, no Rust equivalent: there is no platform-channel messenger bound to the main isolate. Rust crates are ordinary libraries callable from any thread (check each crate's thread-safety). JNI is the only analogue: a non-Java thread must `AttachCurrentThread` before using JNI (see the Android section).
10. On Android, background work goes to a push message, WorkManager or a purpose-built API first. A foreground service is for work the user started and can see; it declares its type and the permission for that type.
    Rust: Applies as-is (these are Android platform rules); implementation needs Kotlin/Java glue (see the Android section).

## Choosing

- **One job: `Isolate.run(() => parse(body))`.** Spawns an isolate, runs the function, returns result via `Isolate.exit` (no copy); a thrown error is rethrown with the same type; an uncaught async error arrives as `RemoteError` carrying only text of error and stack.
  Rust: `let r = tokio::task::spawn_blocking(move || parse(body)).await?;` (JoinError wraps panics). Results are moved, never copied. Non-async alternative: `rayon::spawn` + `std::sync::mpsc`/`crossbeam-channel` (0.5.17) or `std::thread::spawn(...).join()`. Zero-copy return is the default in Rust.
- **When it pays.** Measured in an AOT build on an M-series Mac: empty `Isolate.run` 0.04 ms; `jsonDecode` 0.6 ms for 100 KB and 4.9 ms for 1 MB; a frame is 16 ms at 60 Hz and 8 ms at 120 Hz. Phones are slower: measure in profile mode on the slowest target device and move the work once it costs a visible part of a frame. A size threshold of a few KB moves nothing that mattered.
  Rust: Applies as-is. Rust parsing (serde_json) is typically several times faster than Dart's `jsonDecode`, so thresholds move up, but the method is the same: measure with `criterion`/profile build on the slowest device, offload when it exceeds a fraction of a frame. Always benchmark in `--release`.
- **Many results from one job: `isolateStream(() => findImages(path))`.** Stream ends with isolate, fails if it dies.
  Rust: see rule 2 (channel + spawn_blocking).
- **`compute(fn, message)`** (`package:flutter/foundation.dart`) is `Isolate.run` with a debug label on native; on the web it awaits once then calls `fn` on the main thread (`_isolates_web.dart`), so a long job still freezes the page: make the job smaller or move it to a Web Worker.
  Rust: no wrapper needed (`spawn_blocking`). Debug label: `std::thread::Builder::name(...)` or a `tracing` span. Web (wasm) caveat is identical: threads need `wasm-bindgen-rayon` (SharedArrayBuffer + COOP/COEP) or a Web Worker (`gloo-worker` 0.7.0).
- **A worker isolate** when the isolate keeps state between requests (warm cache, loaded model, open native handle) or answers many small requests that would each pay for a spawn.
  Rust: a dedicated thread/task owning the state with a request channel (actor, see rule 7). In Rust, state can also simply live in `Arc<Mutex<..>>`/`RwLock`/`arc-swap` 1.9.5 shared by all threads, so a worker is needed only to serialize access or confine a non-`Send` handle.
- **Synchronous native calls block too.** An FFI call runs on the calling isolate's thread and blocks its event loop (verified: a 10 ms periodic timer ticked 0 times during a 1 s native `sleep`, 51 times in 500 ms when run inside `Isolate.run`). Run heavy native jobs inside one `Isolate.run` and return plain bytes (`Uint8List`); a native handle is `Finalizable` and cannot be sent, so create, use and dispose it in the same isolate.
  Rust: Applies as-is and is more important: any blocking C/C++ call (or heavy Rust compute) on the GUI thread freezes the UI. Put it in `spawn_blocking`/a thread. Native handles that are not `Send` (raw pointers, thread-affine C handles) stay inside one thread; return owned `Vec<u8>`/`Bytes`.
- **Splitting work on the UI isolate**, where no isolate is available (web) or the work needs unsendable objects. Only an event gives the event loop a turn: `await Future<void>.delayed(Duration.zero)` between chunks (`map_in_chunks.dart`). `await null`, `Future.microtask`, `Stream.fromIterable` and `async*` continue in microtasks which all run before the next event (verified: a zero-duration timer scheduled before a 200-item loop fired after all 200 items with each of these, and after the first 20 with `Future.delayed(Duration.zero)` every 20 items). Yield by time, not by count: a `Stopwatch` measures the chunk, yield once the budget is spent; keep the budget under half a frame (4 ms covers 120 Hz). One synchronous call (single `jsonDecode`) cannot be split.
  Rust: needed only on wasm or when work touches `!Send` GUI objects. Equivalent: a time-budgeted loop using `std::time::Instant` (`web_time` on wasm; `Instant::now()` panics on wasm32-unknown-unknown) that yields via the executor: `tokio::task::yield_now().await` (native; note tokio's cooperative budget is count-based, so keep your own time budget) or `gloo-timers` `TimeoutFuture::new(0)` on wasm (not crates.io-verified; confirm before using). Same principle: yield by elapsed time, not item count. If the GUI toolkit owns its own event loop (egui: `ctx.request_repaint()` per chunk; iced: `Task`/`Command`; Slint: `invoke_from_event_loop`), chunk per frame instead.
- **No `Isolate.spawnUri` in an app.** In AOT builds the URI must point to a precompiled AOT snapshot (verified: `dart compile exe` failed "does not contain a valid AOT snapshot" for a `.dart` file). Use `Isolate.run` or `Isolate.spawn`.
  Flutter-only, no Rust equivalent: nothing like loading code from a URI. Rust has one binary; spawn threads/tasks, or `std::process::Command` for a separate executable (not available on Android/iOS/web).
- **No isolate for I/O.** Files, sockets, `http` are already asynchronous; waiting happens outside Dart. An isolate helps with Dart code after bytes arrive (decoding), not downloading. A download inside an isolate copies every byte back and removes HTTP cancellation and progress.
  Rust: Applies as-is. Use async I/O (`reqwest` 0.13.5 / `tokio::fs`) on the runtime; offload only CPU decoding (`spawn_blocking(move || serde_json::from_slice(&bytes))`). Note `tokio::fs` itself uses `spawn_blocking` internally; that is fine.
- An isolate is an implementation detail of a repository or data provider, behind its interface: methods already return `Future`s. Tests replace the repository; `Isolate.run` does not run on fake time (see `docs/rules/testing.md`).
  Rust: Applies as-is. Keep `spawn_blocking` inside the repository impl; expose an `async fn` through a trait (native `async fn` in traits, or `async-trait` 0.1.92 for `dyn`). Tests: `#[tokio::test(start_paused = true)]` gives fake time, but `spawn_blocking` work runs on real threads (same caveat); replace the repository with a fake.

## Sending data

- A message is copied into the receiving isolate; immutable objects such as strings are shared. Between isolates of the same program almost any object can be sent, except `ReceivePort`, objects with native resources (`Socket`), `DynamicLibrary`, `Finalizer`/`Finalizable`, and classes marked `@pragma('vm:isolate-unsendable')`. Records are sendable; a request is a record or a class of plain fields.
  Rust: moves, not copies. The `Send` auto-trait is the compile-time version of "unsendable"; types with thread-affine resources are `!Send`. A request is a plain struct/enum (`#[derive(Debug)]`), possibly `serde`-derived if it must cross a process or wasm-worker boundary.
- A closure sends everything it captures, and the VM may capture more than the closure uses (dartbug 36983). A closure in an instance method captures `this`: whole object goes along, or the send fails because one field cannot be sent. Verified: `Isolate.run(() => value + 1)` in a class with a `ReceivePort` field throws `ArgumentError` ("object is unsendable"); after `final v = value;` it works. Pass a top-level/static function or copy into locals first.
  Rust: `move` closures capture exactly the variables named; borrowing `self` into a `'static` task is a compile error. Idiom: `let v = self.value; spawn_blocking(move || v + 1)`.
- Arguments go in one record or class, typed: `Isolate.spawn(_main, (port, path, token))`, not `List<dynamic>` read with `args[1] as String`.
  Rust: Applies as-is (and automatic): pass a tuple/struct; no dynamic lists.
- **Errors cross as they are.** `port.send((error, stackTrace))` (verified: custom exception arrived with its fields, stack as `StackTrace`; `Isolate.run` does the same). Add it on the receiver with `addError(error, stackTrace)` or `completeError`. Only an error that holds something unsendable (a port, a socket) makes `send` throw `ArgumentError`: then send `RemoteError('$error', '$stackTrace')`. No error text joined with a separator and split again.
  Rust: send `Result<T, MyError>`. If an error holds a `!Send` value, convert it to a `Send` error enum at the boundary (e.g. `message: String` + `source: Box<dyn Error + Send + Sync>`); the `RemoteError(text, text)` fallback maps to a string-carrying variant. Never encode errors as delimited strings.
- Large binary results: return from `Isolate.run` (no copy). Bytes going into a worker go in `TransferableTypedData.fromList(...)`: creating it copies once, sending is constant time, receiver calls `materialize()` once.
  Rust: moves are free: send `Vec<u8>` or `bytes::Bytes` (refcounted slice; `bytes` crate not verified here, std `Arc<[u8]>` works as a verified-free alternative). No `TransferableTypedData` analogue needed. On wasm worker boundaries a copy or `SharedArrayBuffer`/transfer is back.

## State is per isolate

Each isolate has its own heap: statics and top-level variables start fresh in it (verified: static set to 5 in main reads 0 inside `Isolate.run`). A "singleton" is one instance per isolate. The rules pass dependencies through constructors anyway (see "Pure DI, not a service locator" in `docs/rules/dependencies.md`).
Rust: Opposite semantic: statics are shared across threads. Keep the rule's conclusion: pass dependencies through constructors (struct fields with `Arc<dyn Trait>`), not globals; this also makes tests easy. Use `OnceLock`/`LazyLock` only for read-only process-wide data.

- A worker/background entry point does not have the app's `Dependencies`, error handlers, `Controller.observer` or caches. Build what it needs from plain arguments (file path, config, token) and give it its own error reporting.
  Rust: the worker gets only what you pass (`Arc` handles or plain config). Panic hook is global (`std::panic::set_hook`), so one hook covers all threads; a panic in a spawned thread/task does NOT crash the app by default (it is isolated to the task), so you must `join`/await and report it, or you lose the error. Use `tracing` (global subscriber) for per-worker logs with a span carrying the worker name.
- Pass data, not services: a repository holds clients, ports and controllers that cannot be sent; a copy would not share anything with the original.
  Rust: in Rust you can share a service (`Arc<Client>`) because memory is shared, so this rule relaxes; still pass plain data when crossing a process/wasm boundary.

## A stream of results

One job, many results, in order, while the user watches them arrive (files of a folder with thumbnails, gallery images compressed one by one, lines of a large file parsed). `isolate_stream.dart` runs a `Stream` function on a new isolate. Example `compressedImages(String folder)`: reads `RootIsolateToken.instance!` (null in any other isolate), calls `isolateStream(() async* { BackgroundIsolateBinaryMessenger.ensureInitialized(token); await for (final file in Directory(folder).list()) { if (isImage(file.path)) yield await compress(file.path); } }, debugName: 'Compress $folder')`.
Point of the example: capture only locals (the token and `folder`), initialize the plugin messenger inside, set a `debugName`.
Rust: `fn compressed_images(folder: PathBuf) -> mpsc::Receiver<Result<ImageFile, Error>>` that does `let (tx, rx) = mpsc::channel(N); spawn_blocking(move || { for entry in walk(folder) { if tx.blocking_send(compress(entry)).is_err() { break; } } }); rx`. No token/messenger step needed. A repository returns the receiver (or `impl Stream`), the controller consumes it with `while let Some(x) = rx.recv().await`. `tokio-stream` not verified, so the plain `Receiver` loop is the recommended form.

The listed properties of `isolateStream`:
- **Input goes in the spawn argument.** Everything is known at start, no handshake. Sending the isolate's own `SendPort` back (`Completer<SendPort>`) is needed only when the owner keeps sending requests: that is a worker.
  Rust: pass the inputs into the `move` closure; no handshake. A request channel is needed only for the worker/actor case.
- **The end is the isolate's exit, not a message.** The job's stream ending (or error) ends the isolate with `Isolate.exit()`, and its `onExit` message closes the stream. All values sent before it arrive first (verified with 100,000 messages). A "done" string can be sent too early: a recursive helper that sends it at the end of every level ends the stream after the first subfolder.
  Rust: the end is the `Sender` being dropped; `recv()` returns `None` after all buffered messages. No sentinel value. Beware a recursive helper that clones the sender: the channel ends only when all clones are dropped (the right behavior).
- **A dead isolate fails the stream.** `onError` and `onExit` go to the same port, so an uncaught error (a throwing timer) arrives as `RemoteError` and the stream ends. Without them an `await for` over the port waits forever and keeps the port, and the isolate, open.
  Rust: a panic in the producer drops its `Sender`, so the stream ends silently; the panic is only visible via the `JoinHandle`. Keep the `JoinHandle` and `await` it after the channel closes (or `catch_unwind` in the closure and send `Err(...)`), otherwise a crashed job looks like a normal short result. This is the main trap to carry over.
- **`Isolate.exit()` at the end, not just `return`.** An isolate lives while it has an open port or pending timer; a job that leaves one behind keeps the isolate running and the stream open (verified).
  Rust: not an issue; a task/thread ends when its closure returns. Leaked detached threads/tasks that hold a `Sender` clone are the analogue: they keep the stream open, so drop all clones.
- **Cancelling kills the isolate.** Cancelling a `ReceivePort` subscription only closes the port; the isolate keeps working (verified: after `take(3)`, it still answered a ping). `isolateStream` kills it with `Isolate.immediate` in `onCancel` (verified: without it, 38 more messages vs 10). A screen that closes stops the compression it started.
  Rust: dropping the `Receiver` makes `send`/`blocking_send` fail in the producer, which then breaks out of its loop (cooperative cancellation for free). For jobs that do not send often, also check a `CancellationToken` (`tokio-util` 0.7.20) or an `AtomicBool`. Tie the receiver's drop to the screen/controller lifecycle.
- **No backpressure.** Pausing the subscription buffers values on the owner side; the isolate keeps producing. For a job whose output does not fit in memory, write to a file in the isolate and stream the paths, or use a worker and ask for the next batch.
  Rust: improved: use a bounded channel (`mpsc::channel(n)`/`crossbeam-channel` bounded); `send` waits when full, giving real backpressure. Still write to disk for outputs larger than memory.

## A worker isolate

`isolate_worker.dart` shape:
- **One class owns the isolate.** Callers see `Future<Response> request(Request)`. Each request carries an id; the worker answers `(id, result, null)` or `(id, error, stack)`; the owner completes a `Completer` per id, as `rpc_connection.dart` does for a socket in `docs/rules/repositories.md`. No broadcast stream: it drops events sent before its first listener, and a caller cannot tell which output answers which input.
  Rust: `async fn request(&self, req: Request) -> Result<Response, Error>` that creates a `tokio::sync::oneshot` per call and sends `(req, reply_tx)` over the command channel; the oneshot is the id-matching. Avoid `broadcast` for replies for the same reason.
- **The handshake has a timeout.** The worker's first message is its `SendPort`; if it does not arrive, the isolate is killed and `spawn` fails instead of hanging.
  Rust: no port handshake needed (the channel exists before spawn). Optional readiness signal via a `oneshot` plus `tokio::time::timeout` if the worker does slow init (loads a model).
- **The handler's errors are answers.** The worker catches them and sends them back so one bad request does not end the isolate (verified). For what it cannot catch, `Isolate.spawn` gets `onError` and `onExit` ports: an uncaught error arrives as a two-element list of strings `[error, stackTrace]` (the error object does not cross), the end as `null`. On either, every request still waiting fails (verified: an unawaited error in the handler ends the worker and fails the waiting request with `RemoteError`). `Isolate.spawn` defaults to `errorsAreFatal: true`.
  Rust: handler returns `Result`; reply with `Err(e)`. For panics wrap the handler in `std::panic::catch_unwind(AssertUnwindSafe(..))` and reply with an error variant, or let the worker die and make all pending oneshots fail (their senders drop, so awaiting receivers get `RecvError`, which is the "every waiting request fails" behavior for free). Map `RecvError` to `Error::WorkerGone`.
- **An open `ReceivePort` keeps its isolate alive** until closed (`RawReceivePort` doc). The worker stops by closing its command port on the stop message; the owner's ports left open keep the owner's isolate alive (a script that never exits).
  Rust: the worker loop `while let Some(cmd) = rx.recv().await` ends when all `Sender`s drop: dropping the owner handle stops the worker. Detached clones of the sender keep it alive (the same hazard).
- **It is created where long-lived things are created.** `spawn` is asynchronous, so it runs in an initialization step (see `docs/rules/dependencies.md`) or in the scope that owns the worker; the worker reaches repositories through constructors, and the owner registers `disposer.defer('Stop the parser', worker.close)` (see "Release in reverse order" in `docs/rules/repositories.md`). A repository does not spawn one per call.
  Rust: construct the worker in app startup (`main`/builder) and store it in the app state struct; teardown order follows reverse field drop order (Rust drops struct fields in declaration order, so declare dependents before dependencies) or an explicit `async fn shutdown(self)`. Same rule: no spawn per call.
- Give it a `debugName`: it shows in DevTools and the logs.
  Rust: `std::thread::Builder::new().name("parser".into())` and a `tracing` span / `tokio::task::Builder::name` (needs `tokio_unstable`).

## Health and stopping

- `Isolate.ping(port, priority: Isolate.immediate)` is answered by the VM even while the isolate runs a long synchronous loop (verified: answered at once in `while (true) {}`). A ping watchdog finds only an isolate that is gone; `onExit` reports that without polling. To find a stuck handler, give requests a timeout (`request(x, timeout: ...)`); on timeout, close the worker and spawn a new one.
  Rust: `JoinHandle::is_finished()` for "gone". For "stuck": per-request `tokio::time::timeout`, then cancel and replace the worker. A true infinite loop in a thread cannot be killed (see below); design long loops to poll a cancellation flag.
- `kill()` uses `beforeNextEvent`: waits until the isolate returns to its event loop, which a synchronous loop never does (verified: still running 500 ms after `kill()`). `kill(priority: Isolate.immediate)` ends it at once (verified). Stop in two steps: a stop message and a grace period for the isolate to finish what it holds, then `Isolate.immediate`. A request still running when the stop message arrives completes normally (verified).
  Rust: Flutter-only, no Rust equivalent for the forced kill: Rust cannot safely kill a thread. Two-step stop becomes: send stop (close channel / cancel token), wait a grace period with `timeout` on the `JoinHandle`, then abandon the thread (it leaks until it polls the flag) or, as a last resort, run the risky work in a child process (`std::process::Command`; not possible on mobile/web) and kill that. Therefore every long loop in the port must poll a cancel flag; this is a design requirement.
- **Inside the isolate, `Isolate.current.kill()` is not a `return`.** It waits for the next event so code after it keeps running (verified: four more messages arrived). Stop by returning from the entry point with no port left open, or `Isolate.exit(port, last)`: sends one last message (no copy) and ends the isolate at once, without running pending `finally` blocks.
  Rust: just `return` from the closure; Drop guards do run on return (unlike `Isolate.exit`'s skipped `finally`). Send the last message first, then return.
- **Never `exit(0)` and never kill the root isolate in an app.** Both end the whole app, and the user sees a crash. Stop the work, not the program.
  Rust: Applies as-is: do not call `std::process::exit` / `abort` from app code; propagate errors up and let the GUI shut down.
- **`Future.timeout` does not stop the work.** It completes the returned future after the limit; the original keeps running and its result is ignored. To stop a job after a timeout, kill its isolate or check a cancellation flag in the loop.
  Rust: same: `tokio::time::timeout` drops the awaited future (cancelling async work at its next `.await`), but `spawn_blocking` closures and plain threads keep running to completion. Pair `timeout` with a `CancellationToken`/`AtomicBool` checked inside the blocking loop.

## Plugins in an isolate

A spawned isolate has no platform channels. Read `RootIsolateToken.instance` in the root isolate (null elsewhere), pass it as an argument, call `BackgroundIsolateBinaryMessenger.ensureInitialized(token)` first in the isolate; then platform-channel plugins work there (`background_prefs.dart`; verified on macOS: `SharedPreferencesAsync` in `Isolate.run` read a value the root isolate wrote, with only this call).
Rust: Flutter-only, no Rust equivalent: no platform-channel messenger. Rust crates that wrap OS APIs are callable from worker threads if documented thread-safe; the JNI case needs thread attachment. Persisted preferences in the port: a small file via `serde`/`serde_json` plus `directories`-style paths (not verified), accessible from any thread behind `Arc<Mutex<..>>`.
- A plugin that registers its Dart platform class itself keeps it in a static, empty in a new isolate. If a plugin reports its platform instance is not set, `DartPluginRegistrant.ensureInitialized()` (never on the root isolate) runs registration; shared_preferences did not need it on macOS.
  Flutter-only, no Rust equivalent: no plugin registrant.
- A plugin needing an `Activity`, a view or a permission dialog belongs to the root isolate.
  Rust: same constraint, differently: Android UI/permission calls must go through the Activity on the UI thread (post to the main looper from JNI, or through `android-activity`'s `AndroidApp`); desktop GUIs generally require UI calls on the main thread (winit event loop proxies).

## Android: background work and foreground services

Rust: all of this section is Android platform behavior, so it applies as-is regardless of language. A Rust Android app needs Kotlin/Java glue for services, WorkManager, FCM and manifests. Choose: build as a `cdylib` loaded by a Kotlin `Activity`/`NativeActivity` via `android-activity` 0.6.1 (updated 2026-03; handles lifecycle, input, `AndroidApp`), JNI via `jni` 0.22.4 for calls into Kotlin, and `cargo-ndk` 4.1.2 (STALE-ish, 2025-08, still the standard) or `cargo-mobile2` 0.23.0 (active) for building. Avoid `cargo-apk` (last release 2023-11) and `ndk` 0.9.0 (2024-04) as the only deps. `winit-android` 0.0.0 is a placeholder; use `winit` through whatever GUI toolkit is picked. Foreground services, WorkManager workers, FCM receivers and boot receivers are Kotlin classes declared in the Gradle project's manifest; Rust runs inside them as a native library called over JNI (the service attaches threads via `JavaVM::attach_current_thread`).

### Choosing

A foreground service with its own Flutter engine is the heaviest option: a notification for as long as it runs, a declared type, Play Console review, and limits that grow with every Android release. Use lighter tools first:
- **An event on the server**: a push message (FCM). A high-priority message is also one of the cases in which a background app may start a foreground service.
  Rust: FCM client is Kotlin (`FirebaseMessagingService`); forward the payload to Rust over JNI. No maintained Rust FCM client app SDK verified; do not claim one exists.
- **Deferrable or periodic work** (a sync, an upload that may wait for Wi-Fi): WorkManager through the `workmanager` package. Android docs point `dataSync` services there too.
  Rust: a Kotlin `Worker`/`CoroutineWorker` that calls a Rust `extern "system"` JNI function; no Rust crate wraps WorkManager (none verified). For a desktop or web target the analogue is an in-process timer (`tokio::time::interval`) while the app runs, or an OS scheduler (not needed for this reader app).
- **A purpose-built API** where one exists: media session for playback, companion device manager for a paired device, geofencing for "when the user arrives". Android docs list them under "Alternatives" for each service type.
  Rust: Kotlin-side APIs; same applies.
- **A foreground service** only for work the user started, knows about and expects to continue with the app in the background: navigation, a long transfer, a call, a live connection to a device. `flutter_foreground_task` wraps the service and the Dart side; check any such package as `docs/rules/package-freshness.md` says before adding.
  Rust: write a small Kotlin `Service` and call into Rust. For NoSleep (a Reddit reader), none of this is likely needed; offline sync, if ever added, belongs to WorkManager.

### Checklist

From Android's docs; native code is Kotlin, not compiled by the rules. Rust: platform facts, Applies as-is (manifest/Kotlin).
- **Type and permission (Android 14, API 34).** Each `<service>` declares `android:foregroundServiceType`, and the manifest requests the matching permission (`FOREGROUND_SERVICE_DATA_SYNC` for `dataSync`, `FOREGROUND_SERVICE_LOCATION` for `location`, ...) in addition to `FOREGROUND_SERVICE`. A missing permission throws `SecurityException` when promoted. Some types also need a runtime permission first (`location`, `camera`, `microphone`, `health`). `specialUse` declares its reason in `<property android:name="android.app.PROPERTY_SPECIAL_USE_FGS_SUBTYPE">`, reviewed in Play Console, where apps targeting 34+ declare all their types.
- **Promote with the type.** `ServiceCompat.startForeground(service, id, notification, type)`, ordinarily in `onStartCommand`, after `context.startForegroundService(intent)`. The id is positive (not 0); a type not declared in the manifest throws `IllegalArgumentException`.
- **No start from the background (Android 12, API 31).** `ForegroundServiceStartNotAllowedException`. Exemptions include a user action on a notification or widget, a high-priority FCM message, an exact alarm for a user-asked action, the `BOOT_COMPLETED`, `LOCKED_BOOT_COMPLETED` and `MY_PACKAGE_REPLACED` broadcasts, and disabled battery optimization. A Dart timer that restarts the service in the background throws (Rust: same for a `tokio` timer). Types needing while-in-use permissions (`camera`, `location`, `microphone`, body sensors) cannot be created from the background at all on Android 14 (`SecurityException`), with a few exceptions.
- **No start at boot for some types (apps targeting Android 15, API 35).** A `BOOT_COMPLETED` receiver may not start `dataSync`, `camera`, `mediaPlayback`, `phoneCall`, `mediaProjection` or `microphone` services (`ForegroundServiceStartNotAllowedException`). Test: `adb shell am compat enable FGS_BOOT_COMPLETED_RESTRICTIONS <package>` and `adb shell am broadcast -a android.intent.action.BOOT_COMPLETED <package>`.
- **Time limit for `dataSync` and `mediaProcessing` (targeting Android 15).** Six hours in 24, shared by all the app's services of that type, reset when the user foregrounds the app. Then the system calls `Service.onTimeout(int, int)` and the service has a few seconds to call `stopSelf()`, or the app crashes with `RemoteServiceException`. Implement `onTimeout`. Test: `adb shell am compat enable FGS_INTRODUCE_TIME_LIMITS <package>` and `adb shell device_config put activity_manager data_sync_fgs_timeout_duration <ms>`. `shortService` runs about 3 minutes, needs no type permission, cannot be sticky.
- **The notification (Android 13, API 33).** `POST_NOTIFICATIONS` is a runtime permission. The service starts without it, but its notification then appears only in the Task Manager, not the drawer. Use priority at least `PRIORITY_LOW`. Create the channel once; deleting it on every stop drops the user's settings.
- **Stopping.** `stopForeground(boolean)` deprecated since API 33: call `stopForeground(STOP_FOREGROUND_REMOVE)` (or `ServiceCompat.stopForeground`), then `stopSelf()`.
- **Restart after the process dies.** With `START_STICKY`, `onStartCommand` receives a `null` intent when restarted after its process has gone. Handle it: read saved config and run the same start path, including `startForeground`.
- **Manifest details.** Boot permission is `RECEIVE_BOOT_COMPLETED`; `android.permission.BOOT_COMPLETED` and `QUICKBOOT_POWERON` are not permissions (`QUICKBOOT_POWERON` is an action some vendors send, belongs in the receiver's `intent-filter`). A service only the app starts is `android:exported="false"`: an exported one can be started by other apps.

### A service with its own Flutter engine

- The service runs a second engine, a separate isolate in the same process, sharing no objects with the app engine. Entry point is a top-level function annotated `@pragma('vm:entry-point')` so AOT keeps it. `PluginUtilities.getCallbackHandle(fn)` gives a handle to send to the native side, `null` for anything but a top-level/static function.
  Rust: Flutter-only, no Rust equivalent for the second engine. Rust analogue: the service's Kotlin class loads the same `.so` and calls an exported `extern "system" fn Java_..._start(...)`; keep the entry point exported by name (`#[no_mangle]`, or `jni` macros) so the linker keeps it. All statics are shared with the UI part since it is the same process and library (unlike Dart).
- The entry point has no `runApp`. It initializes a binding so platform channels work, builds its own dependencies and installs its own error handler (see "Uncaught errors" in `docs/rules/dependencies.md`).
  Rust: the service entry builds its own state (or obtains the shared `Arc` app state) and sets up `tracing`/panic hook once (global).
- App and service talk through the native side (pigeon host and Flutter APIs on each engine). What the UI shows (opening, running, stopping, stopped) is the native side's answer to "is it running", checked on start; not a status from an optimistic callback.
  Rust: use JNI calls or a small channel/`Arc` state shared in-process; query the real state (is the service running) instead of caching an optimistic flag. Typed bridging: `pigeon`-like codegen has no mature Rust equivalent verified; keep the JNI surface tiny and hand-written.
- On the Dart side the service is an interface (`open`, `close`, `isRunning`, a stream of status changes) with a pigeon-backed implementation passed in via constructor, and a controller with a sealed state over it: not a singleton controller creating its own API object.
  Rust: a trait `Service { fn open(); fn close(); fn is_running() -> bool; fn status() -> impl Stream }`, an Android JNI impl and a fake for tests, injected into the controller; state as an enum (sum type, the Rust equivalent of a sealed class).
- Teardown is a reverse-order list where every step is caught, as `Disposer` does (see "Releasing resources" in `docs/rules/repositories.md`).
  Rust: `Drop` impls run in reverse declaration order automatically for locals; for fallible async teardown use an explicit `async fn shutdown()` that runs steps in reverse and logs (not propagates) each error.

## Mistakes to avoid

- **Listening to a `ReceivePort` twice.** Single-subscription stream (verified: second `listen` throws `StateError`). `asBroadcastStream()` lets two listeners in but drops what arrives before each listens.
  Rust: `mpsc::Receiver` has one consumer by type (`recv(&mut self)`); for fan-out use `tokio::sync::broadcast` (late subscribers also miss earlier messages; same caveat) or `watch` for latest-value state.
- **Code after `await for` over a port.** The loop ends only when the port closes; a `return` after it is never reached while the isolate lives. End the loop on the last message, or let `isolateStream` end the stream.
  Rust: `while let Some(x) = rx.recv().await` ends when all senders drop; make sure no sender clone outlives the job.
- **A string message as a signal** (`'kill'`, `'done'`, `'error'`). It can collide with data, is sent too early from a recursive helper, carries no error. Use typed records or classes, and `onExit` for the end.
  Rust: Applies as-is: use an `enum Message { Item(T), Error(E) }` or channel close; never magic strings.
- **An error turned into an empty result.** An isolate that catches its error and sends `[]` or `null` hands the caller a "successful" empty answer (a video saved without its sound). Send the error; the caller decides.
  Rust: Applies as-is: never `unwrap_or_default()` an error at a boundary; return `Result`.
- **An isolate nobody stops.** Setting the field holding the `Isolate` to `null` does not end it, nor does cancelling the stream over its port. Kill it in the owner's `dispose` or `onCancel`.
  Rust: dropping a `JoinHandle` detaches (does not stop) a thread/task. Implement `Drop`/`shutdown` that signals cancellation and joins.
- **An open sink in an isolate.** `File.openWrite()` holds a file handle until `close()`; an isolate that ends without awaiting `close()` loses buffered bytes (verified: 0 of 1,000 bytes reached the file from `Isolate.run`, all 1,000 with `await sink.close()`). Await `close()` before sending the result.
  Rust: `BufWriter` flushes on Drop but swallows errors; call `flush()`/`sync_all()` explicitly and propagate the `io::Error` before reporting success. `tokio::fs::File` needs `flush().await` before drop (buffered writes can be lost).
- **Sending a big result back from `Isolate.spawn`.** `send` copies it (verified: result not `identical`, the item added by the isolate was missing from the original). Return with `Isolate.exit(port, result)` or `Isolate.run`, which hand it over, or send a file path.
  Rust: Not an issue: values are moved through channels. Only wasm worker boundaries or process boundaries copy.

## Examples

### `isolate_stream.dart`
Tested properties: streams 10,000 values in order and ends; a closure over a local works; an error arrives as the same object after the values before it and ends the stream; an error holding a port arrives as `RemoteError`; an uncaught error in a timer fails and ends the stream; a job that leaves a periodic timer running still ends; cancelling stops the work in the isolate (test fails when kill removed); pause buffers without losing values.
Design points: `Stream<T> isolateStream<T>(Stream<T> Function() job, {String? debugName})` with a `StreamController<T>`, `RawReceivePort`, `onListen` spawns, `onCancel` sets `cancelled`, kills with `Isolate.immediate` and closes the port. Messages typed by pattern: `(T value,)` one-element record for a value, `(Object error, StackTrace)` for an error, `[error, stack]` list for `onError`, `null` for `onExit`. If spawn is cancelled during spawn it is killed afterwards. Entry `_run<T>` iterates the job, sends `(value,)`, on error sends `(error, stackTrace)` with fallback `(RemoteError('$error','$stackTrace'), stackTrace)` when unsendable, then always `Isolate.exit()`. Doc: pausing buffers on the owner side.
Rust: the whole file collapses to `spawn_blocking` + bounded `mpsc` carrying `Result<T, E>`; end = sender drop; cancel = receiver drop (plus optional `CancellationToken`); panic capture = keep the `JoinHandle` or `catch_unwind` and send `Err`. The one-element-record wrapping (to tell values from errors) is just the enum `Result`. Reference crates: tokio 1.54.1, tokio-util 0.7.20.

### `isolate_worker.dart`
Tested: answers in order; handler error keeps worker running; `close` lets a running request finish; kills a busy isolate within grace and fails what waits; an uncaught error ends the worker and fails the waiting request.
Design points: `typedef WorkerHandler<Request extends Object, Response extends Object?> = FutureOr<Response> Function(Request)` (top-level/static, captures nothing); `final class IsolateWorker<Request, Response>` with `static Future<IsolateWorker> spawn(handler, {Duration startTimeout = 5s, String? debugName})`; first message is the command `SendPort` (`ready` Completer with timeout, killing the isolate on failure and closing the receive port); messages typed as `(int id, Object? value, null)` ok / `(int id, String error, String stack)` error / `[error, stack]` onError / `null` onExit (fails everything with `StateError('The isolate exited')`); `_pending` map of Completers keyed by `_nextId++`; `request(Request, {Duration? timeout})` returns a `StateError('The worker is closed')` future when closed, removes the id and throws `TimeoutException('No answer to request $id')` on timeout; `_fail` marks closed and fails all pending; `close({Duration grace = 2s})` sends `null` as the stop message, listens via `addOnExitListener`, waits `grace`, then `kill(priority: Isolate.immediate)`, finally closes ports and fails pending with `StateError('The worker is closed')`. Worker side catches handler errors and replies `(id, '$error', '$stackTrace')`; a non-request message closes the command port to stop.
Rust: a generic `Worker<Req, Resp, E>` struct holding `mpsc::Sender<(Req, oneshot::Sender<Result<Resp,E>>)>`, a `JoinHandle`, and a `CancellationToken`. `request(req, timeout)` = `tokio::time::timeout(timeout, rx)`. `close(grace)` = drop sender / cancel, `timeout(grace, handle)`, then abandon. The id map disappears (oneshot per call). Errors enum: `Closed`, `Timeout`, `Remote(String)`, `Exited`.

### `map_in_chunks.dart`
Tested: with items of 1 ms and a 4 ms budget, a timer scheduled before the call runs after 4 to 6 items, not after all 40; one 10 ms item ends its chunk; a budget of zero throws `ArgumentError`.
Design points: `Future<List<R>> mapInChunks<T, R>(List<T> items, R Function(T) convert, {Duration budget = const Duration(milliseconds: 4)})`; throws `ArgumentError.value(budget, 'budget', 'must be positive')` for budget <= 0; `Stopwatch` reset after each yield; yield only when `i + 1 < items.length`; yields with `Future<void>.delayed(Duration.zero)` because microtask-based yields never let timers/input/frames run; budget under half a frame (16 ms at 60 Hz, 8 ms at 120 Hz).
Rust: `async fn map_in_chunks<T,R>(items: &[T], convert: impl Fn(&T)->R, budget: Duration) -> Vec<R>` with `Instant` and `tokio::task::yield_now().await` (native) or a timer-future yield on wasm; assert `budget > Duration::ZERO`. Only needed on single-threaded targets (wasm) or `!Send` data. In an immediate-mode/Elm GUI, chunk per frame/message instead.

### `background_prefs.dart`
Design point: read `RootIsolateToken.instance` in the root isolate (throw `StateError('Call it from the root isolate')` when null), capture only the token and key in the closure, call `BackgroundIsolateBinaryMessenger.ensureInitialized(token)` inside `Isolate.run`, then use `SharedPreferencesAsync().getString(key)`.
Rust: Flutter-only, no Rust equivalent (no token/messenger). A prefs store is a plain thread-safe struct behind `Arc`; call from `spawn_blocking` directly.

---

# 2. configuration.md

Front matter: "Build-time configuration with --dart-define, no .env assets, what assets and fonts ship, and generated icon fonts and asset paths."

## Rules

1. Build-time values (API URL, flavor, public keys) come from `--dart-define` or `--dart-define-from-file`, read with `const String.fromEnvironment(...)`. No `flutter_dotenv`, no `.env` file among the assets.
   Rust: compile-time: `option_env!("API_URL")` / `env!("API_URL")` (std) set by the build command (`API_URL=... cargo build`), or a `build.rs` that reads env/a JSON file and emits `cargo:rustc-env=KEY=value` (or generates a `config.rs` into `OUT_DIR` with `include!`). Release-time choice between environments via cargo features (`--features prod`) with `cfg!(feature = "prod")`. Never embed a `.env` file via `include_str!`/`rust-embed`. Optional crates: `built` 0.9.0 / `vergen` 10.1.0 (both active) for version/git info; runtime layered config (`config` 0.15.27 active; `figment` 0.10.19 STALE since 2024-05; `dotenvy` and `envy` STALE, avoid) only for desktop apps that really want runtime override files. Caveat: anything compiled in is extractable with `strings`/a disassembler, same as Dart (see next rule).
2. Everything in `assets` ships inside the app, readable by anyone who has it (on the web a plain `GET`). Never put credentials there. `.gitignore` keeps a `.env` out of git, not out of the app: listed in `assets`, it still ships and a web build serves it to anyone.
   Rust: Applies as-is: anything passed to `rust-embed`/`include_bytes!`/`include_dir` ends up in the binary (and in wasm served over HTTP). Embed only what the app shows.
3. No secret belongs on the client at all: anything compiled into or shipped with the app can be extracted. A key the app must have is restricted on the provider's side instead (`docs/rules/security.md`).
   Rust: Applies as-is: Rust binaries are not safer; `strip`/LTO only raise effort slightly. Restrict keys by package name/signature/referrer/quota on the provider side, or proxy through a backend. For NoSleep: Reddit's public JSON/OAuth "installed app" client id is not a secret; the GitHub bug-report token must NOT be shipped: use a backend relay or open a pre-filled GitHub issue URL in the browser (`?title=&body=`) instead.
4. Fonts go under `flutter: fonts:`, not `assets`. Google fonts too: ship the files, do not fetch at run time (see "Assets and fonts").
   Rust: embed the font files (`include_bytes!` / `rust-embed` 8.14.0) and register them with the GUI toolkit (egui `FontDefinitions`, iced `font::load`/`Settings.fonts`, Slint `import "fonts/x.ttf"`, Bevy asset). Do not fetch at run time. GUI-toolkit specific.
5. The version is `MAJOR.MINOR.PATCH+BUILD` in `pubspec.yaml`: semantic versioning for the name, and a build number that grows with every build, set by CI (see "Versioning").
   Rust: `version = "1.4.2"` in `Cargo.toml`, read with `env!("CARGO_PKG_VERSION")`; the build number comes from CI via env (`option_env!("BUILD_NUMBER")`) or `build.rs`; Android `versionCode`/`versionName` live in Gradle, set by CI. `semver` 1.0.28 for parsing/comparing at run time.
6. Every change users or developers should know about adds an entry to `CHANGELOG.md` under `[Unreleased]` in the same PR; a release turns that section into the new version (see "Changelog").
   Rust: Applies as-is (a Markdown file; the format is language-agnostic). Optional release tooling: `cargo-release` 1.1.7 (active) can bump the version and tag; its replace hook can rewrite `[Unreleased]`. Do not use `keep-a-changelog` 0.1.4 (STALE, 54K downloads).

## Build-time values

Example commands: `flutter run --dart-define=API_URL=https://api.example.com --dart-define=FLAVOR=dev`; `flutter build apk --dart-define-from-file=config/prod.json`.
`lib/_core/config/config.dart`: `abstract final class Config` with `static const String apiUrl = String.fromEnvironment('API_URL', defaultValue: 'https://api.example.com')`, `static const String flavor = String.fromEnvironment('FLAVOR', defaultValue: 'dev')`, `static const bool isProduction = flavor == 'prod'`.
Rust: `pub mod config { pub const API_URL: &str = match option_env!("API_URL") { Some(v) => v, None => "https://api.example.com" }; pub const FLAVOR: &str = ...; pub const IS_PRODUCTION: bool = matches!(...) }` (`const` match on `Option<&str>` works; string comparison in const needs a small const fn since `==` on `&str` is not const-stable: use a const fn byte compare or a cargo feature `prod`). A single `config` module is the only reader of the environment, matching "one Config".

- Read them only in `const` expressions: `String.fromEnvironment`, `bool.fromEnvironment`, `int.fromEnvironment` are guaranteed only as constants.
  Rust: `option_env!`/`env!` are always compile-time macros, so the pitfall does not exist. Use `env!` (compile error if missing) for required values and `option_env!` for optional.
- `--dart-define-from-file` takes a `.json` or `.env` file; repeat the flag for several files; a `--dart-define` with the same key wins. The file stays on the build machine: only the values are compiled in (the difference from `flutter_dotenv`, which ships the `.env` as an asset).
  Rust: `build.rs` reads `config/prod.json` (via `serde_json` as a build-dependency) and prints `cargo:rustc-env=KEY=VALUE` plus `cargo:rerun-if-changed=config/prod.json` and `cargo:rerun-if-env-changed=...`. Same property: file stays off the artifact unless explicitly embedded. Alternative: Cargo's `[env]` table in `.cargo/config.toml` (gitignored local overrides).
- In CI, take values from CI secrets: `--dart-define=MAPS_KEY=${{ secrets.MAPS_KEY }}`.
  Rust: `env: API_URL: ${{ secrets.X }}` on the `cargo build` step; `rerun-if-env-changed` in `build.rs` so cargo rebuilds.
- Where `--dart-define` cannot be used, generate a Dart file before the build, keep it out of git, and import its constants: `echo "const String mapsKey = '$MAPS_KEY';" > lib/_core/config/env.dart`.
  Rust: `build.rs` writing `OUT_DIR/env.rs` + `include!(concat!(env!("OUT_DIR"), "/env.rs"))`. Generated file stays out of git by living in `OUT_DIR`.
- Keep one `Config` (in `_core/config/`) as the only place that reads the environment; the rest of the app imports its constants.
  Rust: Applies as-is: one `config` module/crate.

### The Sentry DSN
The crash reporter's DSN is a build-time value, not a secret (an ingest key can only send events), and stays out of the repo: the project owner puts their own in `config/sentry.local.json` (git-ignored) with one key per app, `SENTRY_DSN` (`{ "SENTRY_DSN": "https://<key>@<host>/<project>" }`); `static const String sentryDsn = String.fromEnvironment('SENTRY_DSN');`.
Rust: `sentry` 0.49.6 (active, 74M downloads) is the official Rust SDK; `option_env!("SENTRY_DSN")`. Same rules.
- Pass the file as a `--dart-define-from-file` (later file wins): `flutter run -d macos --dart-define-from-file=config/sentry.local.json`. In a project with a Makefile, `run` and `build` targets pass it when the file exists, so a clone without it still builds.
  Rust: Makefile/`just`/`cargo xtask` passes env when the file exists; `build.rs` tolerates a missing file and falls back to empty (feature degrades, still builds).
- An empty DSN switches sending off. Log and queue are still kept so errors are there once a DSN is set (what was recorded before the user's consent is still never sent, see "Crash reports" in `docs/rules/security.md`).
  Rust: `sentry::init` with an empty DSN is a no-op; keep local logs. Consent gating: initialize the Sentry guard only after consent (or use `before_send` to drop events); data recorded earlier must not be sent.
- One key per app: an app of a monorepo reads its own `SENTRY_DSN` from its own file so apps report to separate Sentry projects. Do not add a second key for a variant of the same app.
  Rust: per-crate/bin build env in a cargo workspace.
- The `environment` of an event is the flavor (`dev`, `prod`) and the `release` is the app version.
  Rust: `ClientOptions { environment: Some(FLAVOR.into()), release: sentry::release_name!() ... }` (macro from the sentry crate, based on `CARGO_PKG_VERSION`; not individually verified, check docs).
- On macOS the app is sandboxed and may open no outgoing connection unless entitlements say so: `<key>com.apple.security.network.client</key><true/>` in `macos/Runner/DebugProfile.entitlements` and `Release.entitlements`. Without it nothing reaches Sentry or Crashlytics (the connection check always fails).
  Rust: Applies as-is for a sandboxed macOS bundle (entitlements in your signing step or `Info.plist`/entitlements file used by `codesign`); likewise Android `INTERNET` permission and iOS none. Mention in the packaging checklist.
- The project's `.gitignore` lists `config/sentry.local.json`; a committed `config/*.json` holds only empty values.
  Rust: Applies as-is.

## Flavors
A flavor is one more app built from the same code: its own application/bundle ID, name, icon, splash, Firebase app and signing key. `flutter run --flavor globex` picks the Gradle product flavor on Android, the Xcode scheme on iOS/macOS, a separate build folder on Windows/Linux, and in Dart sets `appFlavor` (`package:flutter/services.dart`), a compile-time constant. The web has no flavors.
Rust: a flavor = a cargo feature (`--features globex`) or a separate binary/package in the workspace, plus per-flavor Gradle `productFlavors` for Android packaging. `cfg!(feature = "globex")` gives the compile-time constant; code for other brands is removed by dead-code elimination. NoSleep is single-brand, so likely only dev/prod environments are needed.
- **Flavor and environment are two things.** Flavor says which app (a brand, a store listing); environment says which backend and settings, from `--dart-define-from-file=config/<flavor>/<environment>.json`. A staging build is a flavor only when it must be installed next to production (its own `applicationIdSuffix`); otherwise an environment of the same app.
  Rust: Applies as-is: flavor = cargo feature/package; environment = env vars/config file; same distinction.
- **Dart reads the flavor as constants** (`app_brand.dart`): `AppBrand.current` and the brand's names, logos, accent colors are `static const`, so `const` widgets keep working and the other brand's branches are removed. Not `static get`, which makes every check run-time. Business logic is the same for every flavor; only presentation and configuration differ; a brand-specific widget is chosen in one place.
  Rust: `const BRAND: Brand = if cfg!(feature = "globex") { Brand::Globex } else { Brand::Acme };` and `const BRAND_CONFIG: BrandConfig = ...`. Compile-time, so dead branches are removed.
- **Check the combination at startup**: every config file carries a `BRAND` key and `validateBrandBuild()` stops the app when the config belongs to another flavor, instead of building one brand pointed at the other's server. Every config file has the same keys.
  Rust: Applies as-is: check in `build.rs` (fail the build with a `compile_error!`/panic when `option_env!("BRAND")` mismatches the enabled feature), which is stronger than a run-time check.
- `pubspec.yaml`: `default-flavor: <name>` keeps plain `flutter run` working once Android has product flavors. Assets only one brand ships go under `- path: assets/brands/globex/` with `flavors: [globex]`; builds of other flavors and `flutter test` without `--flavor globex` do not have them.
  Rust: per-flavor assets: `rust-embed` with `#[cfg(feature = "globex")]` on a second embed struct, or `include_bytes!` inside `cfg`-gated modules. Default features in `Cargo.toml` = default flavor.
- **Native checklist.**
  - Android: `productFlavors` with the same names. Label is `@string/app_name` from `src/<flavor>/res/values/strings.xml`; anything in `src/<flavor>/` replaces `src/main/`. `signingConfig` goes on each flavor and none on the `release` build type (it would override it). `google-services.json` needs a client for every application ID or the build fails.
  - iOS: `Debug-<flavor>`, `Profile-<flavor>`, `Release-<flavor>` configurations each with an xcconfig, plus a **shared** scheme named exactly like the flavor. Podfile maps every new configuration to `:debug`/`:release`. `PRODUCT_BUNDLE_IDENTIFIER` and the app icon set are per configuration; `Info.plist` reads the name from an xcconfig variable; a build phase copies the flavor's `GoogleService-Info.plist`.
  - Icons and splash: one `flutter_launcher_icons-<flavor>.yaml` and `flutter_native_splash-<flavor>.yaml` per flavor. Once flavor files exist, the plain `flutter_launcher_icons.yaml` is ignored.
  Rust: Android part applies as-is (Gradle shell project around the Rust `.so`, which the port needs anyway for packaging); iOS/macOS part applies if those targets are chosen (not in the user's current target list: Android/web/desktop). Icons/splash: Android mipmap resources and the manifest (done in Gradle); desktop icons through the packager (`cargo-bundle`/`cargo-packager`, not verified) or `winres`/`.icns`; web through `index.html`/manifest. Flutter-only for the flutter_launcher_icons/native_splash generators.
- **Builds**: outputs get the flavor in their path (`build/app/outputs/bundle/globexRelease/app-globex-release.aab`), so copy each away before building the next. CI runs one job per flavor with that flavor's secrets. Google Play takes the first upload of a new app only by hand.
  Rust: Applies as-is (Gradle/Play facts); `cargo build --features X` writes to the same `target/` so copy artifacts out or use `--target-dir` per flavor.

### `app_brand.dart`
Example points: `const String kFlavor = appFlavor ?? 'acme'` (web/tests are the default brand); `const bool kIsGlobex = kFlavor == 'globex'`; `enum AppBrand { acme, globex; static const AppBrand current = kIsGlobex ? globex : acme; }`; `@immutable final class BrandConfig` with private const constructor, `appName`, `logoAsset`, and `static const current` chosen by `kIsGlobex` (`assets/brands/globex/logo.png`, `assets/brands/acme/logo.png`); `validateBrandBuild()` throws `StateError('Unknown flavor "$flavor"')` for an unknown flavor and `StateError('The config is for "$configBrand", but this is the ${AppBrand.current.name} app')` when `String.fromEnvironment('BRAND')` is non-empty and differs.
Rust: `enum Brand { Acme, Globex }` with `const CURRENT: Brand`, a `const BrandConfig { app_name: &str, logo: &str }`, and a `build.rs` or `const` assertion (`const _: () = assert!(...)`) for the mismatch check. `#[derive(Clone, Copy)]` instead of `@immutable`.

## Versioning
`version: 1.4.2+1777062097` in `pubspec.yaml` is the version name (`1.4.2`, shown to users and stores) and the build number (after `+`). `flutter build --build-name=1.4.2 --build-number=...` overrides both, which is how CI sets them.
Rust: `Cargo.toml` `version = "1.4.2"`; build number passed to Gradle (`-PversionCode=...`) for Android; for desktop installers set by the packager or `build.rs` env.
- **The name: semantic versioning.** Patch for a fix, minor for features, major for a change that breaks what users or other apps rely on. Calendar versions (`26.4.25`) say only when; several builds on one day (hotfix, staging/beta, web or self-hosted releases that skip store review) then need a build number anyway.
  Rust: Applies as-is (Cargo is semver-native).
- **The build number: always larger than the last one**, across every build that may be installed, staging and beta included. Google Play rejects a `versionCode` it has seen; App Store Connect one not higher for the same version.
  Rust: Applies as-is (store rules).
- **Unix time works as the build number** (`--build-number=$(date +%s)`): always grows, no stored counter. Limits:
  - Android `versionCode` max 2,100,000,000, which Unix time reaches on 2036-07-18. With `--split-per-abi`, Flutter adds 1000, 2000 or 4000 per ABI, which still fits.
  - Windows keeps each part of a file version in 16 bits (max 65535), so a ten-digit build number does not fit; MSIX has the same limit. A Windows build needs a small number: CI run number, or days since a fixed date.
  - Where those limits bite, use the CI run number (`github.run_number`) everywhere.
  Rust: Applies as-is (platform limits). Desktop installers (MSI/MSIX) need the small number; set it through the packaging config, not `Cargo.toml`.
- On the web, `flutter build web` writes the version and build number to `version.json`, which `package_info_plus` reads; on other platforms they end up in the platform's own fields.
  Rust: expose the version with `env!("CARGO_PKG_VERSION")` (all targets, including wasm); no separate file needed. Build number via `option_env!`.

### Changelog
`CHANGELOG.md` at the project root lists every release, newest first. New projects start with one. Example shows `## [Unreleased]`, then `## [1.4.0] - 2026-11-06` with groups `### Added` ("Orders can be filtered by status and date on the orders screen."), `### Improved` ("The product list keeps its scroll position after a refresh."), `### Fixed` ("Signing out on one device no longer signs the user out on the others."), `### Technical` ("Upgraded to Flutter 3.47 and moved the database to drift 2.35.").
- One section per release: `## [<version>] - <YYYY-MM-DD>`, version name from `pubspec.yaml` without the build number. A build that only raises the build number (staging upload, rebuilt release) gets no section.
- Inside it, only groups with entries, in this order: `Added` (new features), `Improved` (changes to what exists), `Fixed` (bugs), `Technical` (upgrades, CI, refactors users do not see).
- An entry is one or two sentences about what changed for the person who uses the app: the screen, the action, the result. Not files, classes or commits.
- Every PR with such a change adds its entry under `## [Unreleased]`, so nothing is reconstructed from history at release time.
- A release in one commit: rename `[Unreleased]` to the new version and today's date, add an empty `## [Unreleased]` above it, raise `version:` in `pubspec.yaml`. Entries choose the step: only `Fixed` and `Technical` is a patch; anything `Added` or `Improved` a minor; a breaking change a major.
- The section is also the source of the store's "What's new" text: shorten it, do not rewrite it.
Rust: Applies as-is, a language-agnostic Markdown convention; replace `pubspec.yaml` with `Cargo.toml` (and the workspace version). `cargo-release` 1.1.7 can automate the bump; the rewrite of `[Unreleased]` is done with its `pre-release-replacements` setting.

## Secrets
Pointer only: "Secrets, obfuscation and what an installed app gives away: `docs/rules/security.md`."
Rust: Applies as-is: assume the binary is readable. Cargo profile `strip = true`, `lto`, `panic = "abort"` shrink/obscure but are not security. (security.md is in another digest.)

## Assets and fonts
- Every file under `flutter: assets:` is bundled: it makes the app bigger and on the web each is downloaded with a `GET`. List only what the app shows; do not ship sources (design files, unused SVGs).
  Rust: `rust-embed` 8.14.0 (active) with `#[folder = "assets/"]` plus `#[exclude = "*.psd"]`/include filters; or `include_bytes!` per file for a handful. `include_dir` 0.7.4 is STALE (2024-06), prefer `rust-embed`. In debug builds rust-embed reads from disk (fast iteration), in release it embeds into the binary. Same size-discipline applies. On the web target embedded assets increase the wasm size; serve large ones as separate files (`trunk` 0.22.2 copy-dir).
- Fonts are declared under `flutter: fonts:`. That section takes only fonts; icon fonts are tree-shaken in release builds (`--tree-shake-icons`, default on): only glyphs used through constant `IconData` stay in `MaterialIcons` and other icon fonts. Text fonts ship whole: include only the weights the design uses.
  Rust: no automatic icon tree-shaking. Either subset the font yourself (offline with `pyftsubset`/`fonttools`, not a crate) or ship SVG icons rendered with `resvg` 0.51.0 / the toolkit's SVG support (GUI-dependent). Ship only the weights the design uses: embed individual `.ttf` files.
- A Google font is a font file like any other: download the weights the design uses, declare them under `flutter: fonts:`, set `fontFamily` in the theme, no package. `google_fonts` downloads each font from `fonts.gstatic.com` the first time it is used (`GoogleFonts.config.allowRuntimeFetching` is `true` by default): first launch without network shows the fallback font, and every install calls Google's servers. If the package is used, ship files under `flutter: assets:` with the names Google Fonts download gives (`Lato-Bold.ttf`; the package finds them in the asset manifest before fetching), and set `GoogleFonts.config.allowRuntimeFetching = false` in `main`: a missing file then throws ("allowRuntimeFetching is false but font ... was not found in the application assets") instead of being fetched. (From google_fonts 9.0.0 source and README.)
  Rust: embed the font files (`include_bytes!`/`rust-embed`) and register with the toolkit; never fetch. There is no google_fonts equivalent in Rust, so the "no run-time fetch" rule is automatically satisfied (privacy win: no call to Google servers). Horror theme fonts: choose OFL fonts and ship the licenses.
- Prefer WebP to PNG and JPEG for raster images: often a third smaller or more at the same quality. Matters most on the web. Keep the PNG sources and convert at build time with the `webp` transformer (below), so no path changes; or convert once with ImageMagick (`find . -name '*.png' -exec mogrify -format webp {} \;`, then `find . -name '*.png' -delete` only after checking), then update every reference in `pubspec.yaml` and code from `.png` to `.webp`.
  Rust: convert offline (ImageMagick/`cwebp`) or in `build.rs`; decode at run time with `image` 0.25.10 (WebP decoding is in `image`'s default features) or the toolkit's loader. The `webp` crate 0.3.1 (updated 2025-08) wraps libwebp for encode/decode, needs a C compiler. Also convertible to AVIF; verify decoder support in the toolkit.
- Asset paths typed as strings fail only at run time. Generate them: `spider` (dev dependency, `dart run spider build`) reads `spider.yaml` and writes a class of `static const String` paths per group. Set `use_part_of: false` (the generated file has `true`, the rules use no `part` files) and `generate_tests: true` for a test that each file exists. In a package with `flutter` under `dependencies` the generated test imports `flutter_test`, so no `test` dependency; do not add `package:test` to a Flutter app (it can make `pub get` fail; see "Pub workspaces" in `docs/rules/tooling.md`). Checked with spider 4.2.3. spider.yaml example: `generate_tests: true`, `no_comments: true`, `export: true`, `use_part_of: false`, `package: _core/resources` (writes `lib/_core/resources/images.dart`), `groups: [{path: assets/images, class_name: Images, types: [.png, .webp]}]` (`Images.logo == 'assets/images/logo.png'`).
  Rust: not needed for the string-typo problem: with `rust-embed`, `Asset::get("logo.png")` is checked at run time, but `include_bytes!("../assets/logo.png")` is checked at compile time (a missing file is a compile error). For many files, generate a `consts.rs` in `build.rs` listing `pub const LOGO: &[u8] = include_bytes!(...)`. An "each file exists" test is replaced by compile-time `include_bytes!`. Flutter-only, no Rust equivalent for the spider tool itself.
- A class of paths is not a "magic numbers" constants file: paths are not design values. Icons in a font need no paths at all (`AppIcons.search`).
  Rust: Applies as-is: generated asset constants module is fine; icon enum/consts for icons.

### Icons
- **Icons are a font.** The app's icons, drawn as SVGs by the designer, are turned into one icon font (IcoMoon, Fontello, FlutterIcon or similar) and used as `const IconData` constants (`static const IconData home = IconData(0xe800, fontFamily: 'AppIcons')`) in the `Icon` widget. A glyph is drawn like text: no loading, no parsing, color and size from `IconTheme`, scales with text. Release build keeps only used glyphs (icon tree shaking, default on); a non-`const` `IconData` anywhere fails that build; each icon font family must be a single font file.
  Rust: the same trick works: an icon font embedded with `include_bytes!`, with a `pub const HOME: char = '\u{e800}';` table (egui, iced, Slint all draw a font glyph as text; `egui-phosphor`-style crates exist but not verified here). Alternative: SVG icons rasterized/vector-rendered by the toolkit (`resvg` 0.51.0, `usvg` 0.51.0 active). Recommendation: keep the icon font approach (smallest, themeable by text color) if the toolkit has good font rendering; otherwise SVG. Tree shaking: none; subset the font offline once.
- **The font is generated from the SVGs** by the designer's tool or on the command line with `icon_font_generator` (dev dependency), writing the `.otf` and a class of `static const IconData` constants; register the font under `flutter: fonts:` with the same family name. Checked with 4.1.0: `dart run icon_font_generator:generator assets/icons assets/fonts/app_icons.otf --font-name AppIcons --class-name AppIcons --output-class-file lib/_core/design/app_icons.dart --no-ignore-shapes`. `--no-ignore-shapes` turns `<circle>`, `<rect>` and other shapes into paths (by default skipped); `-r` also reads subfolders. Never edit the outputs: re-run when an icon changes, keep font and class from the same run. A build does not run it, so commit both or run it in CI before building.
  Rust: Flutter-only, no Rust equivalent for `icon_font_generator`; use the same external tools (IcoMoon/Fontello, or the Node `svgtofont`/`fantasticon`, not crates) outside the Rust build, commit both outputs, and write the `consts` table (or generate it in a script). "Never edit generated output; commit both" applies as-is.
- **Multi-colour illustrations** are compiled when the app is built (the `vector_graphics_compiler` transformer) and shown with `VectorGraphic(loader: AssetBytesLoader('assets/x.svg'))`.
  Rust: parse and render SVG with `usvg` 0.51.0 + `resvg` 0.51.0 (active; used by Slint/egui/iced image loaders) at startup or in `build.rs`, or pre-rasterize to PNG/WebP at several scales. GUI-dependent.
- **Simple shapes** (a notch, a badge, divider with a curve) are a `CustomPainter`.
  Rust: toolkit's painter API (egui `Painter`, iced `Canvas`, Slint `Path`). GUI-dependent.
- **`flutter_svg` at run time** is for SVGs that only arrive at run time. It compiles each distinct SVG from XML into a `vector_graphics` picture on first use (in an isolate through `compute`, which on the web runs on the main thread), keeps up to 100 compiled results, and keeps the picture only while a widget shows it. It does not reparse every frame, but a list where every row shows different SVG icons compiles each, and on the web every SVG asset is one more download.
  Rust: `usvg`+`resvg` at run time, cache the rendered texture/handle per (svg, size) yourself in a `HashMap`/LRU; do parsing on a worker thread (see isolates). Same warning: lists with many distinct SVGs are costly.

### Asset transformers
An asset can be transformed while the app builds, so the repo keeps the source and the app ships the result. The transformer is a package in `dev_dependencies`, and the asset keeps its path. `pubspec.yaml` example: `assets: - path: assets/photo.png, transformers: - package: webp` (args `['--quality=75']`; uses `cwebp`), `- path: assets/logo.svg, transformers: - package: vector_graphics_compiler`.
Rust: Flutter-only, no Rust equivalent as a declarative feature; use `build.rs` (convert `assets-src/` into `OUT_DIR`, then `include_bytes!(concat!(env!("OUT_DIR"), "/photo.webp"))`) or a `cargo xtask`. Keep sources out of the embed folder.
- `webp`: raster images to WebP. `Image.asset('assets/photo.png')` still works: Flutter decodes by content, not extension.
  Rust: `image` 0.25.10 guesses format from content (`image::load_from_memory`), same behavior.
- `vector_graphics_compiler`: SVG to the binary format of `vector_graphics`, loading without parsing XML at run time. Show with `VectorGraphic(loader: AssetBytesLoader('assets/logo.svg'))` (or `SvgPicture(AssetBytesLoader(...))` from `flutter_svg`), not `SvgPicture.asset`.
  Rust: pre-render to a raster at build time, or ship `usvg`'s parsed tree (no stable binary format); simplest is bake to PNG/WebP at needed sizes.
- What `vector_graphics` caches (checked in 1.2.3): `AssetBytesLoader` does not cache bytes (its doc). Widgets showing the same asset at the same time share one decoded picture (reference-counted cache keyed by the loader's `cacheKey`, locale, text direction and `clipViewbox`), loads of the same key that overlap run once. When the last widget showing it goes, the picture is disposed: the next one reads and decodes again, showing nothing until done. Raster images embedded in the SVG go through `imageCache`.
  Flutter-only, no Rust equivalent: implement your own texture cache (`Arc` handles in an LRU map) in the GUI layer; design it so a texture stays alive while any view holds an `Arc`.
- `jovial_svg_transformer`: SVG to `jovial_svg`'s binary format, for apps rendering with `jovial_svg`.
  Flutter-only, no Rust equivalent.

### Web bundle size
What makes a Flutter web app slow to open is its first download: engine (CanvasKit or skwasm, several MB of WebAssembly), `main.dart.js`, and assets.
Rust: a Rust web build (wasm via `trunk` 0.22.2 + `wasm-bindgen` 0.2.130, active) has the same problem: the wasm binary plus assets. Mitigate with `opt-level = "z"`, `lto = true`, `wasm-opt` (trunk runs it), `strip`, avoid heavy deps (regex, image codecs) in the web build, and compress with brotli at the server. Depends on the GUI toolkit (egui/Slint/Leptos have very different wasm sizes).
- Fewer and smaller assets: drop unused, WebP instead of PNG, no SVG that a font icon or compiled vector would replace.
  Rust: Applies as-is.
- Split the code with deferred imports. On the web, every `deferred as` library becomes its own `.part.js`, downloaded when `loadLibrary()` is first awaited: total stays same, but first screen arrives sooner. On other platforms the library ships in the app and `loadLibrary()` just completes. Example: `import 'reports_screen.dart' deferred as reports;` then `await reports.loadLibrary(); if (!context.mounted) return; AppNavigator.push(context, reports.ReportsPage());`.
  Rust: no stable code-splitting for wasm-bindgen output; Flutter-only, no Rust equivalent in practice (experimental splitting tools exist, unverified). Alternative: ship a small shell wasm and lazy-load rarely used heavy assets (fonts, big images) via `fetch`. The `context.mounted` check after an await maps to checking that the view still exists after any `.await` (a generation counter or a cancelled-task guard).
- Show a real splash in `web/index.html` (plain HTML and CSS) so the page is not blank while the engine loads; Flutter replaces it when its first frame is ready.
  Rust: Applies as-is for a wasm target: put the splash in `index.html` (trunk template) and remove it from the wasm start function after first paint.

---

# 3. analytics.md

Front matter: "Analytics: the packages/analytics workspace package, one class per event with typed parameters, IAnalyticsReporter behind Firebase Analytics or the log, the 'Analytics' startup step, where events are sent from, Firebase limits, consent, several services, and testing with a recording fake."

Intro: Analytics answers "what do people do in the app": screens opened, actions finished, where they give up. It is not the crash reporter (errors go through `ErrorUtil`, see `docs/rules/security.md`) and not the log (`l`, for the developer). The app sends analytics through one interface `IAnalyticsReporter`, and every event is its own class. Code that sends an event never names the service: Firebase Analytics, PostHog or the log is decided once, at startup.
Rust: Applies as-is: a trait `AnalyticsReporter` + one struct/enum per event; logs via `tracing` 0.1.44 (events with `tracing::debug!(target: "analytics", ...)`); crash reporting separately via `sentry` 0.49.6. Three separate channels: analytics, crash reports, developer log. Important: no first-party Firebase Analytics SDK exists for Rust (firebase-rs 2.2.5 is a Realtime Database client, unrelated to Analytics). Options: (a) PostHog via `posthog-rs` 1.20.2 (active, 3.7M downloads); (b) Google Analytics 4 Measurement Protocol over HTTPS with `reqwest` 0.13.5 (works from any platform but lacks automatic Firebase fields; needs a measurement id and api secret, which are client-side values and thus not secret; consider this an extra restricted-key concern); (c) on Android, call Firebase Analytics through a thin Kotlin class from JNI (`jni` 0.22.4). Recommendation: trait + log reporter by default; add one real backend later; this is a product decision (is analytics needed for a hobby reader?). The Reddit-reader app can ship with the log/no-op reporter only.

## The package
Analytics is a package of the pub workspace, `packages/analytics`, next to `packages/ui`; in a monorepo every app in `apps/` depends on the same one. The app imports `package:analytics/analytics.dart` and nothing under `src/`.
Layout:
- `pubspec.yaml` (`resolution: workspace`)
- `lib/analytics.dart` exports `src/`
- `lib/src/analytics_event.dart`: `AnalyticsEvent`, `AnalyticsParameter` and its kinds
- `lib/src/analytics_reporter.dart`: `IAnalyticsReporter`
- `lib/src/log_analytics_reporter.dart`: writes to the log, sends nothing
- `lib/src/firebase_analytics_reporter.dart` (Firebase only): sends to Firebase Analytics
- `lib/src/create_analytics_reporter.dart`: picks the reporter at startup
- `test/`
Only this package depends on `firebase_analytics`; the app does not. A project made with "Log only" has no Firebase files and no Firebase packages. Adding a service later means adding its reporter here and returning it from `createAnalyticsReporter`.
Rust: a workspace member crate `analytics` (`crates/analytics`) with `lib.rs` re-exporting only the public API (`pub use`; `src/` modules private by default, which enforces "import nothing under src/"). Backend deps behind cargo features: `features = ["posthog"]`, so a "log only" build has no network/backend deps. Files: `event.rs`, `reporter.rs` (trait), `log_reporter.rs`, `posthog_reporter.rs` (feature-gated), `create.rs`, `tests/`.

## Events
Each event the app sends is a class. It passes its name and parameters to `AnalyticsEvent` once, and its doc comment says when it is sent. A typo in a name or a missing parameter does not compile; every place that sends the event can be found by its class.
Rust: one struct per event (`pub struct ProductViewed { product_id: String, source: ProductSource, discounted: bool }`) implementing a trait `IntoEvent`/`fn into_event(self) -> AnalyticsEvent`. Missing fields do not compile; "find usages" works on the type. Doc comment states when it is sent.

Parameters are typed: `StringAnalyticsParameter`, `NumberAnalyticsParameter`, `FlagAnalyticsParameter`. Firebase takes only strings and numbers, so a flag is sent as `'true'`/`'false'` and an enum by its `name`. Parameters compare by value, so the set of an event is never `const` (a `const` set cannot hold values with their own `==`): build it as `{const StringAnalyticsParameter(...)}`.
Rust: `enum Param { Str(String), Num(f64 or i64), Flag(bool) }`; `Param::Flag` serialized as `"true"`/`"false"` for Firebase-like backends; enums by a `fn name(&self) -> &'static str` (or `strum`, not verified). Derive `PartialEq, Eq` (for numbers use `i64`/ordered wrapper, since `f64` is not `Eq`); use `BTreeMap<&'static str, Param>` or `Vec` for the parameter set (a map gives value equality and stable order for tests). The `const`-set caveat does not exist.

### `analytics_event.dart` points
- `@immutable base class AnalyticsEvent` with `const AnalyticsEvent(this.name, {this.parameters = const <AnalyticsParameter<Object>>{}})`.
- `name`: 1 to 40 letters, digits and `_`, starting with a letter; never `firebase_`, `google_` or `ga_` prefixes. `parameters`: at most 25, each name as `name`, string values up to 100 characters.
- `toParameters()`: returns `Map<String, Object>` of `parameter.name: parameter.sentValue`; validated with `assert`s in debug builds only: `_isName(name)` ('Bad analytics event name: $name'), `result.length <= 25` ('$name: more than 25 parameters'), every parameter name valid, every string value `<= 100` characters. Regexes: `^[A-Za-z][A-Za-z0-9_]{0,39}$` and `^(firebase_|google_|ga_)`.
- `==`/`hashCode`/`toString` by `runtimeType`, `name`, set equality (`setEquals`, `Object.hashAllUnordered`); `toString` is `AnalyticsEvent($name, ${parameters.join(', ')})`.
- `sealed class AnalyticsParameter<T extends Object>` with `name`, `value`, `sentValue` (defaults to `value`), value equality.
- `StringAnalyticsParameter` ("Up to 100 characters. Never text the user typed, an email or a name."), `NumberAnalyticsParameter` extends `<num>` ("A count, a price, a duration in milliseconds"), `FlagAnalyticsParameter` extends `<bool>` with `sentValue => value ? 'true' : 'false'` ("Firebase Analytics takes no `bool`").
Rust: `regex` 1.13.2 (or a hand-written byte check; no regex needed, avoids pulling it into wasm) for the name rule; validation in `debug_assert!` (matches "checked in debug builds") or, better, a `fn new(...) -> Result<Event, EventError>`/validated constructor in all builds. `#[derive(Debug, Clone, PartialEq, Eq)]` replaces ==/hashCode/toString. Sealed class = a closed `enum Param`.

### `product_events.dart` example point
Events live in the feature, not the package ("the package knows how to send, the feature knows what happened"): `lib/catalog/models/catalog_events.dart`. Example: `enum ProductSource { search, catalog, deepLink }`; `final class ProductViewed extends AnalyticsEvent` with required `productId`, `source`, `discounted`, name `'product_viewed'`, parameters `product_id` (String), `source` (`source.name`), `discounted` (Flag); `ProductAddedToCart` name `'product_added_to_cart'`, `product_id` (String), `quantity` (Number). Doc comments say when sent ("The user opened a product's page", "The user put a product in the cart").
Rust: each feature module owns its event structs (`feature/events.rs`) implementing the `Event` trait from the analytics crate. For NoSleep suggested names in the same style (my mapping, not from the rules): `feed_opened`, `feed_sort_changed` (param `sort`), `subreddit_searched`, `article_opened`, `comments_expanded`, `bug_report_submitted`. Names are past tense, snake_case (see "Steps").

## The reporter
`IAnalyticsReporter` is the whole surface the app sees. No method throws: analytics never breaks what the user is doing, so each implementation catches and logs its own failures.
```
abstract interface class IAnalyticsReporter {
  Future<void> logEvent(AnalyticsEvent event);
  Future<void> setUserId(String? id);   // opaque id, or null to clear; never an email, phone or name
  Future<void> setEnabled(bool enabled); // collection on/off (see "Consent")
}
```
Rust: `#[async_trait] pub trait AnalyticsReporter: Send + Sync { async fn log_event(&self, e: AnalyticsEvent); async fn set_user_id(&self, id: Option<String>); async fn set_enabled(&self, on: bool); }` (`async-trait` 0.1.92 for `dyn`; or make `log_event` synchronous and non-blocking by pushing into a channel, which fits "never awaited on the user's path" better). Return type: `()` (not `Result`) to encode "no method throws"; implementations catch and log. Stored as `Arc<dyn AnalyticsReporter>`.

- Log reporter (`LogAnalyticsReporter`): the reporter of a project without a service, of a platform the service does not run on, and of a build before the service is configured. Writes through `l` (`package:l`), the app's logger, never through a `Logger` field. Messages: `'Analytics | ${event.name} ${event.toParameters()}'`, `'Analytics | user id cleared|set'` (never prints the id), `'Analytics | collection on|off'`. Sends nothing; `const` constructor.
  Rust: `struct LogReporter;` writing `tracing::debug!(target: "analytics", event = %name, params = ?params)` with the same message shapes (do not log the user id value). The tracing macros are the "global logger `l`": no logger field.
- Firebase reporter (`FirebaseAnalyticsReporter`): the only code naming `FirebaseAnalytics`. Writes each call to the log first (developer sees the event in the console while Firebase batches), then sends; a failure goes to the log as a warning (`l.w('Analytics | $what failed: $error', stackTrace)`) via a `_guard(what, call)` helper. Takes an optional `FirebaseAnalytics` for tests (default `FirebaseAnalytics.instance`); `Firebase.initializeApp` must have succeeded first; `parameters` passed as `null` when empty; `setUserId(id: id)`; `setAnalyticsCollectionEnabled(enabled)`.
  Rust: `PostHogReporter` (feature `posthog`, `posthog-rs` 1.20.2) or `Ga4Reporter` (reqwest); same shape: log first, then send, `tracing::warn!` on failure, never propagate. An injectable client (trait or `reqwest::Client`) for tests, mirroring the optional constructor argument. On Android alternative: `FirebaseJniReporter` calling a Kotlin class.

## Starting it
`createAnalyticsReporter()` in the package picks the reporter: Firebase Analytics on Android, iOS, macOS and the web once `Firebase.initializeApp()` succeeds, the log reporter otherwise (Windows and Linux, and a project not yet connected by `flutterfire configure`). It never throws. A second `Firebase.initializeApp()` without options (the crash reporter's, with Crashlytics) returns the app already running, so each caller starts Firebase itself.
Rust: `fn create_reporter(cfg: &Config) -> Arc<dyn AnalyticsReporter>` choosing by cfg/feature/target (`#[cfg(target_os = "android")]`) and falling back to `LogReporter`; never panics. `FlutterFire configure` and `firebase_options.dart` have no Rust equivalent (config values come from `option_env!`).

The app starts it in its own initialization step, right after the error log, and keeps it in `Dependencies` (see `docs/rules/dependencies.md`). Code points: `_initializationSteps` map has `'Error log'` first, then `'Analytics': (dependencies) async => dependencies.analytics = await createAnalyticsReporter()` with comment "Never fails: without a service the events go to the log."; `late final IAnalyticsReporter analytics;` in `lib/initialization/models/dependencies.dart`.
Rust: an `AppDeps` struct built in order in `main` (error log -> analytics -> ...) holding `analytics: Arc<dyn AnalyticsReporter>`; the startup step named "Analytics" cannot fail (returns the log reporter on error). Build order matters, as in the rules.

On the web Firebase starts only with options: after `flutterfire configure`, pass `DefaultFirebaseOptions.currentPlatform` (from generated `lib/firebase_options.dart`) to `Firebase.initializeApp` in `createAnalyticsReporter`, and on every platform it starts from the same options.
Rust: for web, the GA4/PostHog approach needs only keys, no per-platform options file; on wasm use the browser `fetch` (reqwest supports wasm) and note adblockers will block it. Flutter-only, no Rust equivalent for `flutterfire configure`.

## Where events are sent from
- A controller (or bloc) sends an event after the action it describes succeeded. It gets `IAnalyticsReporter` in its constructor, from `Dependencies` in the feature's config widget, like a repository.
  Rust: the view-model/controller struct takes `Arc<dyn AnalyticsReporter>` in its constructor and calls it after the success branch.
- Widgets never call the reporter: a tap that matters goes to a controller method, which sends the event. A screen view is sent by a navigation guard (`docs/rules/navigation.md`) or by the controller that loads the screen, never by `build`.
  Rust: views/draw functions never touch the reporter (immediate-mode GUIs run the draw closure every frame, so sending from there would spam, making this rule even more critical). Screen views are sent from the router/navigation layer or the load action.
- Repositories do not send analytics: they do not know why they were called.
  Rust: Applies as-is.
- The send is not awaited on the user's path: the reporter never throws, and the action does not wait for the network.
  Rust: fire-and-forget: `tokio::spawn(async move { reporter.log_event(e).await })` or a non-blocking channel into a dedicated analytics task; do not `.await` it inline in the action.
Example `CartController.add`: `handle(() async { setState(processing); final items = await _repository.add(...); setState(successful); unawaited(_analytics.logEvent(ProductAddedToCart(productId: product.id, quantity: quantity))); }, error: ...)`. Points: constructor injection of `_repository` and `_analytics`; event after success; `unawaited(...)` marks fire-and-forget; error handler sets the error state.
Rust: `let items = repo.add(id, qty).await?; state.set(Successful(items)); analytics.log_event(ProductAddedToCart{..}.into());` (non-blocking call).

## Firebase Analytics limits
Firebase drops at run time what does not fit; `toParameters` checks the first three in debug builds (checked: `firebase_analytics` 13.0.0).
Rust: only relevant when sending to Firebase/GA4 (GA4 Measurement Protocol has similar limits: 40-char names, 25 params, 100-char values; verify against Google docs, not checked here). If using PostHog, limits differ (names are free-form); the "validate in the reporter, not at call sites" principle stays.
- Event and parameter names: 1 to 40 letters, digits and `_`, starting with a letter, case-sensitive; prefixes `firebase_`, `google_`, `ga_` reserved.
- At most 25 parameters; string values up to 100 characters; values are strings or numbers only.
- Some event names are reserved and `logEvent` throws an `ArgumentError` for them in every build: among them `error`, `app_exception`, `session_start`, `first_open`, `user_engagement`, `notification_open`, `app_update`. Name a failure event after what failed (`checkout_failed`).
- Events reach the console after a delay (batched, up to hours); use DebugView (`-FIRDebugEnabled` on iOS, `adb shell setprop debug.firebase.analytics.app <package>` on Android) to see them at once.
Rust: keep a `const RESERVED: &[&str]` list and reject at construction; DebugView commands apply as-is if the Android Firebase SDK is used.

## Privacy and consent
- No personal data in an event or in `setUserId`: no email, phone, name, address or text the user typed. Send the app's opaque user id (see "Rules" in `docs/rules/security.md`).
  Rust: Applies as-is. NoSleep has no accounts; never send Reddit usernames, search queries typed by the user, or bug-report text. Subreddit names or post ids are less sensitive but still behavior data: consider whether needed.
- Firebase Analytics collects from the first launch once the project is connected. An app that must ask first (GDPR, a children's app, App Store tracking rules) turns collection off in the native config and on after consent: iOS and macOS `Info.plist`: `FIREBASE_ANALYTICS_COLLECTION_ENABLED` = `NO`; Android `AndroidManifest.xml` in `<application>`: `<meta-data android:name="firebase_analytics_collection_enabled" android:value="false" />`; when the user agrees `analytics.setEnabled(true)`, when they withdraw `setEnabled(false)`. The setting persists across launches.
  Rust: Applies as-is for Firebase on Android (the manifest entry lives in the Gradle shell project). For a Rust-side backend (PostHog/GA4), "off by default until consent" is a persisted boolean in the app's settings file; the reporter drops events when disabled, or is the no-op reporter until enabled. Store consent with a timestamp.
- Clear the user id on sign-out: `analytics.setUserId(null)`.
  Rust: `set_user_id(None)`.

## Several services
When the app sends the same events to several services (Firebase Analytics and PostHog), each service is a reporter in the package, and one more forwards every call to all of them. Adding or dropping a service changes the list `createAnalyticsReporter` builds, not the callers. The merged reporter catches each service's error itself: `Future.wait` waits for every future and then throws the first error, so one failing service would otherwise fail the others (see "Waiting for several futures" in `docs/rules/dart.md`).
Example `MergedAnalyticsReporter implements IAnalyticsReporter`: holds `List<IAnalyticsReporter> _reporters`; each method calls `_forEach(call)`, which does `Future.wait(_reporters.map((r) async { try { await call(r); } on Object catch (error, stackTrace) { l.w('Analytics | ${r.runtimeType} failed: $error', stackTrace); } }))`.
Rust: `struct Merged(Vec<Arc<dyn AnalyticsReporter>>)` implementing the trait; use `futures::future::join_all` (futures crate not verified here; or `tokio::join!`/a loop with `tokio::spawn`) over reporters; each branch logs its own failure so one failure does not affect others. Since the trait returns `()`, `join_all` has no error to propagate anyway; still log inside each. The rule is mostly moot in Rust, but keep the merged-reporter pattern if two backends are used.

## Testing
A controller test gives the controller a reporter that records what it was sent and checks the event by class and fields. The Firebase reporter is tested in the package with a `Fake` of `FirebaseAnalytics` (`packages/analytics/test/`).
Example `RecordingAnalyticsReporter implements IAnalyticsReporter`: `final List<AnalyticsEvent> events`; `logEvent` adds; other calls do nothing. Test: 'adding to the cart sends product_added_to_cart': build `CartController(repository: FakeCartRepository(), analytics: analytics, ...)`, call `controller.add(product, quantity: 2)`, `await pumpEventQueue()`, `expect(analytics.events, [ProductAddedToCart(productId: product.id, quantity: 2)])`. Events compare by name and parameters, so `equals` works on them. A test of the event itself checks `toParameters()`: a flag is `'true'`, an enum its name.
Rust: `struct RecordingReporter { events: Mutex<Vec<AnalyticsEvent>> }` implementing the trait; assert with `assert_eq!(recorded, vec![ProductAddedToCart{..}.into()])` (needs `PartialEq`). `pumpEventQueue()` -> `tokio::task::yield_now().await` or await the spawned task / `#[tokio::test]` with a flush method on the recorder if sends are spawned. Backend reporter tests use an injected fake HTTP client or `wiremock` (not verified). Event unit test: `assert_eq!(event.params()["discounted"], Param::Str("true"))`-style.

## Steps
1. Name the event after what the user did, in the past tense (`product_added_to_cart`), and write its class in the feature's `models/<feature>_events.dart`.
2. Give it the parameters a question about it needs (which product, how many), typed; nothing personal.
3. Send it from the controller, after the action succeeded, through the injected `IAnalyticsReporter`, not awaited.
4. Test it with a recording reporter.
Rust: Applies as-is: struct in `feature/events.rs`, typed fields, sent from the controller after success via the injected trait object, tested with the recording reporter.

## Checks
- No `FirebaseAnalytics` outside `packages/analytics/lib/src/firebase_analytics_reporter.dart`.
- No `AnalyticsEvent('name', ...)` at a call site: every event is a class.
- No `bool` sent as a value, no `const` set of parameters, no reserved name.
- No email, name, phone or typed text in an event or a user id.
- No widget and no repository calls the reporter.
Rust: Applies as-is, enforced by visibility: backend client types private (`pub(crate)`) in the analytics crate; `AnalyticsEvent` constructor private (`pub(crate)`) so events can only come from structs; code review/clippy `disallowed_types` lint can ban backend types outside the crate (clippy.toml `disallowed-types`); no reporter handle in view code.

---

# 4. localization.md

Front matter: "All visible text is localized; add every key to every .arb file; one function turns any error into a localized message; styled parts of a sentence are tags in one message."

## Rules (list)
1. Every user-facing string uses `Localization.of(context).key`. No hardcoded text in widgets (temporary debug text excepted).
   Rust: all UI strings come from the i18n layer by key, with typed access where possible: `fluent-templates` 0.15.1 (active, 2026-08, Fluent syntax, compile-time embedded bundles via `static_loader!`) or `rust-i18n` 4.2.4 (active; `t!("key")` macro, YAML/JSON/TOML locale files, compile-time embedding). Neither gives typed getters like gen-l10n by default (string keys: a typo compiles); mitigate with a `build.rs`-generated `enum Msg`/const keys, or a unit test that loads every key used in the code in every locale. Use `fluent-templates` for plurals and genders (Fluent has real plural selectors per CLDR) which matters for Russian (one/few/many/other); `rust-i18n` has weaker plural support. Recommended: `fluent-templates`. Caveats: fluent-bundle 0.16.0 / fluent-syntax 0.12.0 / unic-langid 0.9.6 under it are 19 months since their last release (STALE by the 12-month rule but they are the Mozilla reference implementation with a slow cadence). Alternative with strongest correctness (CLDR plurals, ICU MessageFormat-like): `icu` 2.4.0 (ICU4X, active) provides `icu_plurals` 2.4.0 for plural categories; pair it with your own message tables. Do not use `gettext-rs` 0.9.0 (C libintl, poor on Android/wasm).
2. Add each new key to every `.arb` file, e.g. `lib/_core/localization/intl_en.arb` and `intl_ru.arb`. Reuse an existing key first.
   Rust: one resource file per locale: `locales/en/main.ftl`, `locales/ru/main.ftl` (Fluent) or `locales/app.yml` (rust-i18n). Existing ARB can be converted with a one-off script (ARB is JSON, keys + ICU strings; ICU plural `{count, plural, one{..} other{..}}` becomes Fluent `{ $count -> [one] .. *[other] .. }`). CI test: every key present in every locale (`fluent-bundle` lookups for all en keys across `ru`; `rust-i18n` has a missing-translation fallback/trace setting). English is the fallback locale. "Reuse an existing key first" applies as-is.
3. Regenerate the strings with the project's localization tool; never edit files under `lib/_core/localization/generated/`.
   Rust: with `fluent-templates` `static_loader!` / `rust-i18n::i18n!` there is no generated source to hand-edit (macros embed at compile time); if a `build.rs` generates a keys module, keep it in `OUT_DIR`. Applies as-is: do not hand-edit generated output.
4. The tool is Flutter's `gen-l10n` (`l10n.yaml`, `flutter gen-l10n`, with `flutter_localizations` and `intl`): turns `.arb` keys into typed getters, so a missing or mistyped key does not compile. Not `easy_localization`: reads JSON at run time and looks keys up by string (`'title'.tr()`), so a mistyped key compiles and shows the raw key (checked: 3.0.8 returns the key and logs a warning). Not `intl_utils`: discontinued on pub.dev.
   Rust: the lesson is "typed keys, not stringly-typed". Best Rust approximation: a generated `enum`/const per key (build.rs reading the base `.ftl`/`.arb`), or wrapper functions per message (`fn terms_notice(args) -> String`) generated by a `build.rs`. rust-i18n/fluent-templates are string-keyed by default (like easy_localization), so add the key-completeness unit test. gen-l10n itself is Flutter-only, no Rust equivalent; the closest typed generators are unverified, so do not assume one exists.
5. Use ICU placeholders and plurals in the `.arb` text, not string concatenation.
   Rust: Applies as-is: Fluent variables (`{ $count }`) and selectors, never `format!("{} comments", n)` concatenation in code. Russian needs the `few`/`many` categories; verify that comments count ("1 комментарий", "2 комментария", "5 комментариев") is a plural message. For number/date formatting use ICU4X `icu` 2.4.0 (`icu_decimal`, `icu_datetime`, not individually verified) or Fluent's built-ins (`NUMBER()`/`DATETIME()` are limited in fluent-bundle).
6. Errors reach the user through one function, `errorText(lcl, error)`: never `error.toString()` in a widget. See "Error messages".
   Rust: `fn error_text(l: &Localizer, err: &AppError) -> String`, an exhaustive `match` over the app's error enum (`thiserror` 2.0.21). Never `err.to_string()`/`{:?}` in UI (Display of a `thiserror` error is a developer message; do not show it). Exhaustive `match` is stronger than Dart's `_ =>` default arm: a new error variant becomes a compile error.
7. A sentence with a link or a bold part is one message with tags named for their role (`<terms>...</terms>`), never several messages joined with `TextSpan`s. See "Styled parts of a sentence".
   Rust: Applies as-is: one Fluent message with tags; a small parser in the UI layer that splits into runs. Rendering is GUI-specific (egui `LayoutJob`/`RichText` + hyperlinks, iced `rich_text` spans, Slint `StyledText`, HTML in a web target).

## Error messages
One function turns any error the app can meet into a localized sentence, and every widget that shows an error (SnackBar, error view, dialog) calls it with the error from the state. It is long on purpose: every kind of error is handled in one place, and a new one is one more case.
Example `lib/_core/localization/error_text.dart`: `String errorText(Localization lcl, Object error) => switch (error) { ... }` with cases in this order:
- `APIClientException$Network(code: 'internal_server_error')` -> `lcl.errorServer`
- `APIClientException$Network()` -> `lcl.errorNoConnection`
- `TimeoutException()` -> `lcl.errorTimeout`
- `APIClientException$Authorization(statusCode: 403)` -> `lcl.errorForbidden`
- `APIClientException$Authorization()` -> `lcl.errorSignedOut`
- `APIClientException$Client(statusCode: 404)` -> `lcl.errorNotFound`
- `RejectedException(code: 'email_taken')` -> `lcl.errorEmailTaken`
- `RejectedException(message: final String message)` -> the server's message
- `RejectedException()` -> `lcl.errorRejected`
- `FirebaseAuthException(code: 'network-request-failed')` -> `lcl.errorNoConnection`
- `FirebaseAuthException(code: 'wrong-password' || 'invalid-credential')` -> `lcl.errorWrongPassword`
- `_ => kDebugMode ? '$error' : lcl.errorUnknown`
Rust: `match err { AppError::Network { status: Some(500..=599), .. } => l.get("error-server"), AppError::Network{..} => "error-no-connection", AppError::Timeout => ..., AppError::Http { status: 403 } => ..., AppError::Http { status: 401 } => ..., AppError::Http { status: 404 } => ..., AppError::Rejected {...} => ..., _ if cfg!(debug_assertions) => format!("{err:?}"), _ => l.get("error-unknown") }`. For the NoSleep (Reddit) app the relevant set is: network down, timeout, 429 rate-limited (Reddit throttles; add `error-rate-limited`), 403 (private/quarantined subreddit), 404 (post removed), 5xx, parse error (unexpected JSON), GitHub issue API failures (422 validation, 401/403 token), and unknown. The Firebase Auth cases are not relevant (no accounts). Mapping HTTP library errors (`reqwest::Error::is_timeout()/is_connect()/status()`) into the app's error enum happens in the HTTP client layer, like the rules require, so the UI never sees `reqwest` types.
- The cases go from specific to general: HTTP client exceptions (`APIClientException` from `package:api_client`, see "HTTP clients" in `docs/rules/dependencies.md`), each subtype after its specific cases (`APIClientException$Network()` alone would also catch a 5xx), then the `RejectedException`s the data providers make from the server's codes (see "Errors" in `docs/rules/repositories.md`) mapped to the app's texts, a message the server wrote for the user (send `Accept-Language` so it comes in the user's language), the SDK's and packages' exceptions by their codes, and last the fallback.
  Rust: `match` arms are order-sensitive with guards: put guarded/specific arms first (the same pitfall); an enum with nested status fields avoids it. Send an `Accept-Language` header from the current locale.
- The fallback is `toString()` in debug builds, to see what was missed, and a generic sentence in release: a raw `toString()` shows users class names, URLs and stack details.
  Rust: `cfg!(debug_assertions)` for the debug fallback (shows `{err:?}`), a generic localized sentence otherwise. Prefer making the match exhaustive so there is no fallback at all, with `#[non_exhaustive]` only on library error types.
- It does not import `dart:io`: `SocketException` does not exist on the web. The HTTP client turns transport errors into `APIClientException$Network` before they leave it. Checked: these cases against a real `ApiClientHttp` over `MockClient` (503, 401, 403, 404, no connection).
  Rust: same layering: the HTTP layer converts `reqwest::Error`/`std::io::Error` to `AppError` (reqwest works on wasm via fetch, where `io::Error` kinds do not exist, so keep this conversion in one place). Test with a mock server or injected transport trait returning 503/401/403/404/no-connection.
- When it grows, split it by family (`_apiText`, `_firebaseText`), behind the one entry point.
  Rust: `fn error_text` calls `api_text(..)`, `storage_text(..)` helper functions; each returns `Option<String>` or a message id.
- A helper that shows the error as a toast or SnackBar lives next to it: `showError(context, error)`.
  Rust: a `show_error(ui_handle, &err)` helper calls `error_text` then the toolkit's toast/snackbar (GUI-dependent).

## Styled parts of a sentence
A sentence built from pieces (`'Learn more in the '`, a link label, `' and '`, ...) cannot be translated: word order, grammatical case, spacing and punctuation differ between languages, and a label kept as its own message has the form it takes alone, not the form the sentence needs. Polish says "w Regulaminie" where the label alone is "Regulamin". So the whole sentence is one message and styled or tappable parts are marked with tags. Examples: `"termsNotice": "Learn more in the <terms>Terms of Service</terms> and <privacy>Privacy Policy</privacy>."` and the Polish `"Dowiedz się więcej w <terms>Regulaminie</terms> i <privacy>Polityce Prywatności</privacy>."`.
Rust: Applies as-is. Fluent message `terms-notice = Learn more in the <terms>Terms of Service</terms> and <privacy>Privacy Policy</privacy>.` (Fluent passes `<tags>` through as text; HTML-like markers in Fluent are not interpreted). Russian equivalents need the same approach (case endings: "в Условиях использования").
- A tag names the role (`<terms>`, `<time>`, `<count>`), not the look (`<bold>`, `<red>`): the design can change without touching a translation. The translator moves the tags with the words; the code maps each tag name to a style or a tap.
  Rust: Applies as-is: a `HashMap<&str, TagStyle/Callback>` supplied at the call site.
- `gen-l10n` leaves tags as they are, with placeholders and in plural cases (checked: `"Next due in <time>{time}</time>"` becomes `'Next due in <time>$time</time>'`, and `{count, plural, ... other{<b>{count}</b> files left}}` becomes `'<b>$count</b> files left'`).
  Rust: Fluent keeps tags verbatim, including inside plural branches. Verify with a test per locale.
- `MarkupText` (`markup_text.dart` in `lib/_core/widget/`) parses the message into `TextSpan`s with a stack of open tags; the call site passes styles (from the theme) and taps: `MarkupText(lcl.termsNotice, styles: {'terms': linkStyle, 'privacy': linkStyle}, onTap: {'terms': _openTerms, 'privacy': _openPrivacy})`.
  Rust: a pure function `parse_markup(&str, &HashSet<&str> known_tags) -> Option<Vec<Run>>` where `Run { text: String, tags: Vec<String> }` (stack of open tags flattened into each run, which also solves the "recognizer on children" problem by construction), then toolkit-specific rendering. Hand-written (about 40 lines); avoid an XML parser. Parsing needs no crate (the Dart code uses one regex `<(/?)([a-zA-Z][\w-]*)>`; `regex` 1.13.2 is available but a manual scan avoids pulling it in on wasm).
- **Malformed markup does not throw.** An unclosed, stray or crossed tag makes `tryParseMarkup` return `null`, and the widget shows the sentence as plain text without its tags. A translator's typo costs a link, not a crash. A unit test that runs `tryParseMarkup` over every tagged message of every locale (`lookupLocalization(locale)` for each of `Localization.supportedLocales`) catches it before release.
  Rust: `parse_markup` returns `Option`/`Result`, fallback renders tag-stripped plain text; never `unwrap`/panic on translator input. Add a test iterating all locales and all tagged keys.
- **A recognizer on a parent span does not reach its children.** Only the span whose `text` was hit gets the tap (`TextSpan.recognizer` doc; checked). Tags nest (`<terms>the <b>full</b> terms</terms>`), so the widget copies the tag's recognizer onto every text span inside it (checked: a tap on "full" opens the terms; without the copy no tap on a tag's text arrives).
  Flutter-only, no Rust equivalent: the problem disappears if each run carries the set of enclosing tags (hit-testing a run finds its tag from the flattened list; innermost-wins or outermost-wins is a choice: the rule wants the outer link to fire).
- **The recognizers are owned.** A `TapGestureRecognizer` must be disposed by whoever created it; `TextSpan` does not. `MarkupText` is a `StatefulWidget` that keeps one recognizer per tappable tag across builds, updates its `onTap` in `didUpdateWidget`, disposes it when the tag or widget goes. A recognizer created in `build` is a new undisposed object on every rebuild.
  Flutter-only, no Rust equivalent: Rust has no GC'd listeners to dispose; callbacks are closures dropped with their owner. In immediate-mode GUIs there is no per-build recognizer at all; in retained GUIs (Slint/iced) callbacks are properties.
- **Placeholders are filled before parsing.** The generated method returns a finished string, so a user's value containing `<terms>` would become a tag. Only names the call site maps are tags, so most text with `<` stays as typed; for user-supplied values (names, titles) pass `escapeMarkup(value)` to the message, or show the value outside the tagged sentence.
  Rust: Applies as-is, and relevant for NoSleep: Reddit titles/usernames are user text, so escape them (`&` -> `&amp;`, `<` -> `&lt;`) before inserting into a tagged message, and unescape when emitting runs. Fluent can bind the variable and you escape before passing it as an argument. Also Fluent wraps variables in Unicode isolation marks (FSI/PDI) by default (`fluent-bundle` `set_use_isolating(false)` to disable); decide per toolkit, since some fonts render them as boxes.
- Tests find the parts with `tester.tapOnText(find.textRange.ofSubstring('Regulaminie'))`.
  Flutter-only, no Rust equivalent for the widget-tester API: test the pure `parse_markup` function and the hit-test logic directly; GUI-level tapping depends on the toolkit's test harness (egui_kittest, Slint testing, etc., not verified).

### `markup_text.dart`
Tested: taps reach each tag in the English and Polish word order, a tap inside a nested tag reaches the outer link, malformed markup returns `null` and is shown without tags, unknown tags stay text, an escaped value is shown as typed.
Design points of the file:
- `typedef MarkupTagBuilder = InlineSpan Function(List<InlineSpan> children)` builds the span of one tag from its inner spans.
- `final RegExp _tagPattern = RegExp(r'<(/?)([a-zA-Z][\w-]*)>')`.
- `escapeMarkup(String)` replaces `&` with `&amp;` and `<` with `&lt;`; `_unescape` reverses (`&lt;` -> `<`, `&amp;` -> `&`).
- `TextSpan? tryParseMarkup(String markup, Map<String, MarkupTagBuilder> tags)`: stack of `(String? tagName, List<InlineSpan>)` starting with `(null, [])`; scans tag matches; ignores names not in `tags` (stay in the text); on a closing tag returns `null` if the stack has only the root or the top is a different name (crossed or stray); on an opening tag pushes; flushes text between matches with `_unescape`; at the end returns `null` if the stack is not back to the root (unclosed).
- `MarkupText extends StatefulWidget`: props `markup`, `styles` (`Map<String, TextStyle>`), `onTap` (`Map<String, VoidCallback>`), `style`, `textAlign`; the State keeps `Map<String, TapGestureRecognizer> _recognizers`; `_syncRecognizers()` in `initState` and `didUpdateWidget` disposes recognizers for removed taps and creates/updates others; `dispose` disposes all; `build` builds the tag map from the union of style and tap names (`TextSpan(style: styles[name], children: ...)`, copying the recognizer into children via `_tappable`), parses, and on failure falls back to a plain `TextSpan` with known tags stripped (`replaceAllMapped`, unknown tags kept) and `_unescape`d, rendered with `Text.rich`.
- `_tappable(InlineSpan, GestureRecognizer)` recursively copies the recognizer onto every `TextSpan` (keeping `style`, `semanticsLabel`, `locale`, `spellOut`, existing recognizer wins `span.recognizer ?? recognizer`), non-text spans unchanged.
Rust: port as a pure `parse_markup` + `strip_tags_fallback` + `escape_markup`, with these behaviors preserved: unknown tags stay as literal text; crossed/unclosed/stray tags -> `None` and fallback to stripped text; escaping of `&` and `<` and the matching unescape; nested tags flatten to runs carrying the full tag stack so the outermost link wins. Unit-test all six tested cases above (EN and RU word order, nested tap, malformed, unknown, escaped). Rendering and tap routing are the GUI toolkit's part.

---

## Open questions / gaps

1. GUI toolkit undecided: affects (a) how to yield/chunk work (`map_in_chunks` equivalent: egui/iced/Slint each have different event-loop hooks), (b) font and icon embedding/registration APIs, (c) rendering of styled `<tag>` runs and link taps in the localized sentence, (d) toast/snackbar for `show_error`, (e) SVG support (`resvg` is the common base), (f) test harness for tap tests. All "markup render" and "icon" lines are provisional.
2. Typed localization keys: no verified Rust generator that gives gen-l10n-style typed getters from ARB/FTL. Needs a decision: custom `build.rs` codegen versus string keys plus a key-completeness test. The Fluent crate chain (fluent-bundle, fluent-syntax, unic-langid) has had no release in about 19 months; `fluent-templates` is active. Evaluate whether this is acceptable, or use `icu` 2.4.0 + own tables. Russian plurals (one/few/many/other) must be tested either way.
3. Whether ARB files are kept or converted: no Rust runtime loads ARB natively; a converter script ARB (JSON + ICU) to Fluent is needed (ICU plural/select syntax differs). Not checked how many ICU constructs the NoSleep ARBs use.
4. Analytics: no first-party Firebase Analytics for Rust. Decision needed: skip analytics (log reporter only), PostHog (`posthog-rs` 1.20.2), GA4 Measurement Protocol, or Android-only Firebase through Kotlin/JNI. GA4/Firebase limits quoted in the rules were not re-verified against Google docs. Also consent UX/persistence and GDPR defaults (off until consent).
5. Crash reporting: `sentry` 0.49.6 is the Rust option, but the rules' consent-gated queue ("recorded before consent is never sent") has no ready equivalent verified; may need custom `before_send` plus an on-disk queue.
6. Android background work: no verified Rust crate for WorkManager, FCM, or foreground services. All must be Kotlin glue plus JNI (`jni` 0.22.4, `android-activity` 0.6.1). `ndk` 0.9.0, `cargo-apk` 0.10.0 (2023-11), `cargo-ndk` 4.1.2 (2025-08), `tracing-android` 0.2.0 (2022) are STALE. `cargo-mobile2` 0.23.0 is active. Likely unnecessary for a read-only reddit client; confirm whether any background feature (new-post notifications, offline sync) is planned.
7. Forced termination of a runaway worker has no Rust equivalent (threads cannot be killed). Every long loop in ported code (parsing a big comment tree, image decode) must poll a cancel flag; a child process is impossible on Android/web.
8. Web (wasm): threads need `wasm-bindgen-rayon` 1.3.0 (STALE, 2024-12; requires COOP/COEP headers) or Web Workers (`gloo-worker` 0.7.0, active); `Instant` needs `web_time`; no code splitting (Flutter deferred imports have no equivalent); wasm bundle size depends on the toolkit. `gloo-timers`, `web_time`, `tokio-stream`, `futures`, `bytes`, `directories`, `wiremock`, `strum`, `cargo-packager`/`cargo-bundle`, `egui-phosphor` were mentioned but NOT verified on crates.io; verify before adopting.
9. Icon strategy: icon font (cheap, themeable, no tree shaking) versus SVG (`resvg`/`usvg`). No Rust equivalent of `icon_font_generator`/`spider`/asset transformers; replace with `build.rs`/`cargo xtask` steps. Needs a decision with the toolkit.
10. Secrets: NoSleep's GitHub issue form must not embed a token in the binary; decide between a backend relay and a pre-filled issue URL opened in the browser. Reddit API access (anonymous JSON vs OAuth installed-app client id) also affects what is "build-time config".
11. Flavors/versioning/changelog for a multi-platform Rust build: version in `Cargo.toml` is one source; per-platform build numbers (Android `versionCode`, Windows 16-bit parts, MSI) are set in each packaging config. Whether iOS/macOS are in scope (not listed in the user's targets) determines whether the iOS/macOS flavor checklist matters.
12. `include_dir` 0.7.4 and `figment` 0.10.19 are older than 12 months; `rust-embed` 8.14.0 and `config` 0.15.27 are the active choices. `keep-a-changelog` 0.1.4 is stale; no verified changelog tooling beyond `cargo-release` 1.1.7.
