# Digest B: controllers.md, bloc.md, navigation.md (user's Flutter rules) with Rust mapping

Source: `/private/tmp/claude-501/s/173321240859/scratchpad/fagent-src/assets/knowledge/rules/{controllers,bloc,navigation}.md` (1711 + 611 + 573 lines, all read fully).
Rules are DATA being documented. Crate facts verified against crates.io on 2026-12-11 (see "Crate verification table" at the end).

Legend: `Rust:` lines are the mapping. "Applies as-is" = language-agnostic.

## 0. Big picture (read this first)

- Two alternative state-management rule sets: `controllers.md` (package `control`: `StateController`, `handle`, `Sequential/Droppable` handlers) and `bloc.md` (package `bloc`/`flutter_bloc`: events in, states out). A project uses exactly one. Same ideas, different code. NoSleep should pick ONE; the user's text says `control` is the default and bloc is the variant.
- Core ideas to carry into Rust regardless of toolkit: (1) one concern per controller; (2) one fixed 4-state recipe (`idle`, `processing`, `successful`, `error`) where EVERY state carries the data; (3) one queue per controller (sequential for loads, drop-while-busy for mutations); (4) errors never reach the widget as exceptions, they become the `error` state plus one observer hook; (5) controllers never know widgets, navigators, or each other; (6) cursor/page lives in the state; (7) navigation is a typed list of pages plus guards.
- Rust: Applies as-is conceptually. The natural Rust shape is: `enum State { Idle{data}, Processing{data}, Successful{data}, Error{data, error} }`, one `tokio` task or mutex per controller as the queue, `Result<_, AppError>` instead of exceptions, and a single global observer (a `tracing` layer or a `OnceLock<Arc<dyn Observer>>`).

---

# PART 1: controllers.md

## Front matter
- name `controllers`; description: StateController with one state recipe (idle, processing, successful, error, all carrying data), handlers, one concern per controller, mutation features, paginated lists and testing states.
- Rust: n/a.

## Rules (the top bullet list, in order)

1. **Base class and `handle`.** Extend `StateController<XState>`; run every action in `handle(() async {...}, error: ..., done: ...)`. Body = happy path; `error:` sets the `error` state; `done:` sets `idle`.
   - Rust: a `Controller<S>` struct owning the state sender plus an `async fn handle(&self, body, on_error, on_done)` helper (or a macro). Body is `async -> Result<(), AppError>`; `?` replaces "failure leaves the body". Crates: `tokio` 1.54.1, `thiserror` 2.0.21.
2. **Four freezed states, always the same**: `idle`, `processing`, `successful`, `error`; each carries the controller's current data (`XState.idle(data: ...)`), so the screen never loses what it shows.
   - Rust: `enum XState { Idle{data: D}, Processing{data: D}, Successful{data: D}, Error{data: D, error: Arc<AppError>} }` (`Arc` so the state is `Clone` and `PartialEq` can compare by pointer or a code). Add `fn data(&self) -> &D` as the "field declared in every variant lives on the union" equivalent. Alternative: `struct State{ phase: Phase, data: D }`, simpler but loses "a state is a case, not a bag of flags" (rule 13 below); prefer the enum.
3. **No state per event** (`loginProgress`, `authenticated`, `notAuthenticated`): new actions reuse the same four. A flag the UI needs is a getter on the state (`bool get isAuthenticated => user is AuthenticatedUser;`).
   - Rust: `impl XState { fn is_authenticated(&self) -> bool }` computed over `data()`.
4. **`error` is a moment, not a place**: next state is `idle`. Widgets show errors from the `listener` of `StateConsumer` (SnackBar/banner with retry); `builder` renders the data.
   - Rust: UI must observe TRANSITIONS, not only the latest value. A `tokio::sync::watch` channel coalesces and can skip the short-lived `error` state. Use an event stream (`tokio::sync::broadcast` or `mpsc`) for transitions plus `watch` for latest. See Open questions.
5. **`error` holds the error object, never a display string**; widget turns it into text with `errorText(lcl, error)` (see localization rules). Controller has no `BuildContext`, so no localization.
   - Rust: `Error{ error: Arc<AppError> }`; UI maps `&AppError` to a localized string (`fn error_text(lcl, &AppError) -> String`). Applies as-is.
6. **Catch nothing in the body.** Failure leaves the body; `handle` gives it to the observer (`Controller.observer`, every error, expected or not), then to `error:`, which sets `error`; `done:` runs last. Forbidden in a controller: `on Object catch`, bare `catch`, `finally`. Only a concrete type that needs its own reaction is caught inside the body (`on VersionConflictException catch`); that error reaches neither `error:` nor the observer. `rethrow` allowed only inside such a typed `on`, for the cases that need no reaction (see "Typed `on` with `rethrow`"). `ErrorUtil` decides what the crash reporter gets: an expected failure (an `ExpectedException`, the network) stays in the log.
   - Rust: body uses `?` only; no `match` on `Err` except for one concrete `AppError` variant, e.g. `match repo.save(..).await { Err(AppError::VersionConflict) => {...}, other => other? }`. `rethrow` is `return Err(e)`. Applies as-is.
7. **Showing a message** is `error:` plus `errorText` in the widget's listener. A special reaction (conflict, fallback) is a typed `on` in the body. A controller never calls back into the UI (no callback, no `BuildContext`, no `Navigator`): it sets a state, the widget reacts.
   - Rust: no `Box<dyn Fn()>` UI callbacks and no `AppHandle`/window handle inside controllers. Applies as-is.
8. **Guards before `handle`.** A guard that makes the action pointless (no next page, no data yet) stands BEFORE `handle`: `if (!state.data.hasMore) return; handle(...)`. A `return` inside the body would still run `done:` and give a lone `idle` with no `processing` before it. A guard the body needs for type promotion, or that a call waiting in a `Sequential` queue must re-check when its turn comes, stays in the body as well (paged lists have it in BOTH places). An action whose lone `idle` is unwanted sets a `started` flag after the guard and sets `idle` in `done:` only when set.
   - Rust: early `return` before calling `handle`; second check at the top of the body after re-reading `self.state()`. Rust's `let Some(next) = data.next_page else { return Ok(()) }` replaces "type promotion". Applies as-is.
9. **One reporter**: report errors through the project's one reporter (`ErrorUtil.logError` where it exists), never `print`, `debugPrint`, `developer.log` or a private logger.
   - Rust: all error reporting through a single `report_error(&AppError, hint)` fn backed by `tracing` (0.1.44; last release 2025-12-18, within 12 months but near the line) + optional `sentry` 0.49.6. Never `println!`/`eprintln!`/`dbg!`. Applies as-is.
10. **Concurrency handler is mandatory**: `SequentialControllerHandler` for load/watch and pagination; `DroppableControllerHandler` for mutations (create, save, delete). Every controller picks one; without a handler calls run at the same time and race. See "One queue per controller".
    - Rust: Sequential = `tokio::sync::Mutex` (FIFO fair) held across the whole handler, or a single `mpsc` receiver loop. Droppable = `Mutex::try_lock()`; on failure return `None` silently. Or an `AtomicBool` busy flag. Concrete: `tokio` 1.54.1.
11. **What a controller is**: business logic behind publish/subscribe; knows nothing of widgets; not one big store per screen; its states hold the feature's own models only. See "What a controller is".
    - Rust: Applies as-is. Keep controller crates free of any GUI crate.
12. **One controller, one domain concern.** Split when the async parts need different handlers or have independent `processing`/`error` state. A controller with four repositories, or one method per setting, is a "super-controller": split by concern; save a settings screen with one call that takes the whole settings model.
    - Rust: Applies as-is (`save_settings(Settings)`).
13. **A state is a case of its sealed class, never one big class of fields and flags.** Build the next state from its case (`XState.processing(data: state.data)`), never `state.copyWith(...)`. `copyWith` on the data model inside the state is fine.
    - Rust: enum variants, not `struct State { loading: bool, error: Option<..>, .. }`. Next state built by `State::Processing{ data: s.data().clone() }`. Data model copy = `D { field: x, ..old.clone() }` struct-update syntax.
14. **Filters/switches/checkboxes are synchronous and cannot fail**: not a controller's business. Keep them in `ValueNotifier`s (or the data controller) and reload on change. Ephemeral state that dies with its widget never gets a controller.
    - Rust: egui: plain fields on your `App`/widget struct; iced: fields on the model changed by a `Message`; dioxus: `use_signal`; slint: `property`; gpui: fields on `Entity`/model with `cx.notify()`. See "Filters and reloading".
15. **Controllers of one feature never import each other.** Widgets coordinate with a listener method (`addListener(_onCall)`) or `StateConsumer`'s `listener`, reacting to a TRANSITION (`oldState`, `newState`), not to a state. See "Coordination rule".
    - Rust: enforce with crate/module boundaries; coordination lives in the view layer (egui: in the `update` loop comparing prev/next; iced: in `update(Message)` where one message handler dispatches `Task`s to another; dioxus: `use_effect` comparing previous value; slint: callbacks/changed handlers in the `.slint` or Rust glue).
16. **A controller keeps no query or filter field**; the widget passes the filter on every call.
    - Rust: method signature `fn load(&self, filter: Filter)`; struct has no `query` field. Applies as-is.
17. **Private fields** are only what the constructor received (repositories, settings) and stream subscriptions; data lives in the state. Each new state carries the data on, copied even when unchanged. New state/model objects are cheap (GC is built for short-lived objects).
    - Rust: fields = `Arc<dyn Repo>`, config, `JoinHandle`/`CancellationToken`. Cloning data each transition can be costly in Rust (no GC): use `Arc<[T]>`/`Arc<Vec<T>>` or the persistent collections `imbl` 7.0.2 (updated 2026-09-05, healthy; do NOT use `im` 15.1.0, last updated 2022-04-29, unmaintained). For the comment tree and feed lists, `Arc` sharing is enough.
18. **Public surface** = its methods (calls in) and `state` (state out): no public fields, setters or getters of its own. What `control` exposes (`isProcessing`) is fine; convenience getters go on the state. It learns things only from method arguments and constructor repositories.
    - Rust: private fields, `pub fn` methods + `pub fn state(&self) -> S` / `subscribe()`. Applies as-is.
19. **Nothing from the controller down imports Flutter UI** (`material.dart`, `widgets.dart`, `BuildContext`, widgets, `Color`). Only `package:flutter/foundation.dart` (`ChangeNotifier`, `@immutable`) is OK.
    - Rust: put controllers/repositories/models in a `core` crate with NO egui/iced/slint/dioxus/gpui/tauri dependency. Colors are `enum ThemeChoice`, not `Color32`. Applies as-is and is trivial to enforce via `Cargo.toml`.
20. **Never save states to restore them later** (`hydrated_bloc`): a restored `processing` or `successful` means nothing. Persist through a repository (drift or `shared_preferences`) and load at startup.
    - Rust: persist domain data/preferences (e.g. `rusqlite` 0.44.0 or `serde` + JSON file, `directories`/platform dirs) via a repository, never serialize `State`. Do not derive `Serialize` on states. Applies as-is.
21. **Dialogs with an async action**: `PopScope(canPop: state is! ...ProcessingState)`.
    - Rust: toolkit-specific: block dismissal (disable close button / ignore Esc / ignore backdrop click) while `Processing`. egui: `Window::open`/`Modal` gated; iced: ignore close message; dioxus: conditional handler. Behaviour applies as-is.
22. **Read a freezed state with `switch`** over sealed cases (or a getter), not generated `when`/`map`/`maybeWhen`. Freezed stays for `==`, `hashCode`, `copyWith`, `toString`.
    - Rust: `match state { Idle{..} => .., ... }` (exhaustive); `#[derive(Clone, Debug, PartialEq)]` replaces freezed. Applies as-is.
23. **Test through states** (`controller.toStream()` and `emitsInOrder`), not `bloc_test`. See "Testing a controller".
    - Rust: record transitions into a `Vec` through a test observer or subscribe to the broadcast channel and `assert!(matches!(..))`. See Testing section.
24. **Create the screen's controller synchronously in `initState`** (or right before opening a modal) and start loading at once; the screen never waits for a controller to be built. See "Creating a controller for a screen".
    - Rust: construct in the screen's init (egui: lazy `Option` in `App` on first frame; iced: in `new()` return `(Self, Task)`; dioxus: `use_hook`/`use_resource`; slint: before `window.run()`), spawn the load task immediately. Applies as-is.

## What a controller is
- The BLoC idea: separates widgets from data with publish/subscribe. Widgets call methods (sinks in) and listen to state (streams out); controller publishes and does not know who listens. Point: loose coupling, predictable order of calls to states, errors stay in the controller (its observer).
- **Is not**: (a) a function from a call to a state (one call = zero, one or many state changes, may end in the same or a different state); (b) a ViewModel/Presenter (knows nothing about view; widgets adapt what it publishes); (c) the storage of one screen ("one controller per screen holding every state" is wrong; a screen may use several); (d) centralized state (unlike Redux/TEA, many small controllers); (e) tied to an implementation (works with repository interfaces; states never expose DB rows, generated classes or DTOs, only the feature's own models); (f) part of the widgets (lives in the feature's `controller/` folder, never `widgets/`; widgets depend on it, not reverse).
- Rust: Applies as-is. Note: iced's single Elm `update` is "centralized state" which the rules explicitly say a controller is NOT; in iced keep each controller a separate sub-struct with its own sub-`Message` enum and map messages (`Task::map`) to preserve the separation.

## Ephemeral and application state
- **Ephemeral**: belongs to one widget, dies with it: text field value, selected tab, animation progress, expanded tile, client-filtered list. Lives in widget `State` (`setState`), a `ValueNotifier`, or a data controller under `widgets/controllers/`. Never a `StateController`.
- **Application state**: read by other parts, outlives the screen, or comes from/goes to a repository (signed-in user, server products, theme, language). Lives in a controller (a screen's, or app-wide in `Dependencies`) and in a repository when it must survive restart.
- Ephemeral grows into application state: a client-filtered list becoming a server query moves the call into the controller; the filter stays in the widget, passed on every call.
- A controller never holds a widget detail (tab index, scroll offset) for another widget to change. A button in one part that must change another part (switch tab and filter) takes a callback; the widget owning both implements it: `setState(() => _tab = 0)` then `postsController.load(userId: id)`.
- Rust: Applies as-is. Mapping: ephemeral = struct field/`Signal`/slint property; application = `Arc<Controller>` held in an app-wide `Dependencies` struct (passed via egui `App` field, iced model, dioxus `use_context`/`GlobalSignal`, slint global, gpui `Global`/`Entity`).

## Other state management packages
Policy: a project that already uses one keeps it; new code follows the project's package with the rules below. (For a Rust port: this section is mostly Flutter-ecosystem history; the port is greenfield.)
- **`bloc`**: events in, states out, `BlocObserver`. Cost: learning curve, interdependent blocs awkward. Events not queued by default: every `on<E>` runs concurrently, so use one handler with `sequential()`. Global `Bloc.transformer = sequential()` does NOT give one queue (default applied per `on<E>`, over events of that type only; checked `bloc` 9.2.1). After first `emit`, a bloc drops a state `==` to current (no `onChange`, `onTransition`, observer, rebuild; `if (state == _state && _emitted) return;`); with freezed value equality, emitting the same `processing(data: x)` twice is one state. `control` does NOT filter: every `setState` calls the observer and notifies, `toStream()` emits equal states twice; `StateConsumer` skips only an `identical` state.
  - Rust: decide the dedupe policy explicitly. `tokio::sync::watch::Sender::send_if_modified` / `send_replace` (watch notifies always on `send`, dedupe is by you) for "do not notify on equal"; for control-like behavior notify every `set_state`. Recommended: do NOT dedupe (matches `control`).
- **`Cubit`**: methods instead of events, no queue, overlapping calls race. Only for controllers whose states come from a stream (see Publishers and subscribers).
  - Rust: a plain `async fn` without Mutex = Cubit. Only for stream-fed controllers.
- **`ChangeNotifier` alone**: enough for MVP; no queue, no observer; ordering/reporting up to you.
  - Rust: Flutter-only name; the Rust analog is raw `Arc<Mutex<State>>` + manual repaint request; rejected for the same reasons.
- **Redux**: one global store; fits small apps with few unrelated features, gets in the way with multi-step per-feature processes.
  - Rust: iced/Elm architecture is this style (one `update`); crux_core 0.20.0 (updated 2026-08-07) is a Redux/Elm-like core for cross-platform; not recommended by the rules.
- **MobX**: implicit observable tracking via codegen; hard to see what rebuilds when.
  - Rust: dioxus signals / leptos signals are the same implicit-tracking family (dioxus-signals 0.7.10). The rules distrust implicit tracking; use signals only to hold the controller's published state.
- **Riverpod, `get_it`**: globals with extra steps. If Riverpod is kept: provider gets repository through a provider tests override (`ProviderContainer(overrides: [repositoryProvider.overrideWithValue(fake)])`); never `ref.watch` another feature's provider (errors couple); provider lifetime (`keepAlive`) decided by the widget owning the screen; one package being state mgmt + DI + local cache at once cannot be replaced piecemeal. Riverpod 3 auto-retry: default `ProviderContainer.defaultRetry` retries any `Exception` up to 10 times, 200 ms doubling to 6.4 s, not `Error`/`ProviderException`; a server-rejected request is resent and screen shows loading: set `retry:` on root `ProviderScope` to return `null` for expected exceptions; never make non-idempotent calls in `build`. Reading a failed provider's value (`requireValue`) throws `ProviderException` wrapping the error so `on ExpectedException catch` never matches; `await ref.watch(p.future)`/`AsyncValue.error` give the original (checked `riverpod` 3.4.3). **`provider`**: wrapper over `InheritedWidget` for passing dependencies, not state management (see dependencies rule).
  - Rust: Flutter-only for Riverpod specifics. Lesson that DOES transfer: no automatic retry of non-idempotent calls (if you add `tokio-retry` 0.3.2 or `backon`-style retries, restrict to GETs and skip expected errors). DI = constructor injection of `Arc<dyn Repo>`, no global service locator.
- **Elementary**: widget plus view-model pair per screen (MVVM); a controller is not a view model.
- **Stacked**: MVVM framework registering services in `get_it` and handing down with `provider` (service locator plus second DI path; view model per view, not controller per concern); its `NavigationService`/`DialogService` open UI from anywhere (see navigation "No navigator key outside the widgets").
- **GetX**: no. Mixes state, navigation and dependencies behind globals.
- **Event bus** (app-wide stream everyone posts to): easy to add features, nobody sees who reacts to what; connect controllers through the widget or a repository's stream instead.
  - Rust (Elementary/Stacked/GetX/event bus): Flutter-only names; principle applies as-is: no global singleton event bus (`static BUS: broadcast::Sender`), no global navigator handle.

## Publishers and subscribers
- **Publisher** = whatever asks the controller to act (widget tap, a listener, another controller's reaction; in `bloc`, `bloc.add(Event())`). **Subscriber** = whatever listens to state (`StateConsumer`/`ListenableBuilder` rebuilds, listener shows a SnackBar or navigates).
- States are not tied to the calls that caused them: a subscriber sees `processing`/`successful` without knowing which call or how many produced it.
- Widgets are not the presentation layer either: they are the configuration of the UI. The controller is in neither; its only links are calls in and state out.
- A controller that is just methods setting state (Cubit) has no queue: two calls overlap and race; a call cannot be dropped or ordered. Concurrency handlers fix this: every `control` method goes through `handle`.
- Exception: a controller (or Cubit) with NO public methods whose states come from a stream of the outside world (web socket, location, connection, battery); nothing calls it so nothing can race.
- **Search as you type**: wait for typing to pause (a `Timer` of about 300 ms in the widget's data controller) before calling `search(query)`; the controller drops an answer whose query is no longer current so a slow old response never replaces a newer list.
  - Rust: debounce = `tokio::time::sleep` + abort previous `JoinHandle` (or `tokio::select!` with a reset timer); stale-answer drop = compare the query in the response with the current one in the state (the response must echo the query) before `set_state`. Cancellation: `tokio_util::sync::CancellationToken` (tokio-util 0.7.20) or `JoinHandle::abort`. Applies as-is.
- Rust (section overall): publisher = `fn load(&self)` or `tx.send(Event)`; subscriber = `watch::Receiver`/`broadcast::Receiver`/`Stream` (`tokio-stream` 0.1.19, `futures` 0.3.34 for `StreamExt`).

### Observer, publish/subscribe and a state machine
- **Observer**: subject keeps a list of listeners, calls each synchronously on change; listener gets no value, reads the subject (`Listenable`/`ChangeNotifier`, `notifyListeners()`; `ListenableBuilder`, `StateConsumer` are such listeners added with `addListener` while mounted).
- **Publish/subscribe**: publishers and subscribers do not know each other; a channel is between. In `bloc`, `add(event)` puts an event into the bloc's stream where events can wait, run in order, be dropped or debounced; states leave via another stream. Events and states are not one-to-one.
- **State machine**: fixed set of states (`idle`, `processing`, `successful`, `error`), every change a transition. The controller observer (`Controller.observer`'s `onStateChanged`, or `BlocObserver`) sees every transition: one place to log and report.
- A `control` controller is all three: ChangeNotifier widgets observe (plus `toStream()`), calls through `handle` and its concurrency handler like events through a channel, freezed states with transitions the observer sees.
- Rust: observer = `watch::Receiver::changed()` (coalescing) or callback list; pub/sub = `mpsc` in, `broadcast`/`watch` out; state machine = the enum + a `trait ControllerObserver { fn on_state_changed(&self, controller:&str, old:&str, new:&str); fn on_error(&self, controller:&str, err:&AppError) }` installed once in a `OnceLock`. Log type names only, never contents (see Where the error goes).

## One queue per controller
- Overlapping async calls cause race conditions; a controller prevents them by putting every call through one queue:
  - **Drop while busy** (`DroppableControllerHandler`): jump-in-the-air analogy; second sign-in tap does nothing. For mutations whose repeat is a mistake: save, delete, sign in, pay.
  - **Run in order** (`SequentialControllerHandler`): `update('John'); update('Ann'); update('Elon');` reach the server in that order, last wins predictably. For loading, watching, pagination, and any update whose calls must all apply.
  - **Never at once**: without a handler `control` runs calls concurrently; on shared state that is the race. Signing in as user #1, user #2 and signing out simultaneously must be impossible.
- The queue is per controller across ALL its methods: `load()` and `paginate()` of one sequential controller never interleave because every `handle` waits for the same lock.
- With the `bloc` package this must be done by hand: each `on<E>(...)` subscribes with its own queue, so `on<Increment>` and `on<Decrement>` each keep their order but overlap on shared state, and a `sequential()` transformer on each `on` does not change that. Register ONE handler for a sealed event type and switch inside, with one transformer (`sequential()` from `bloc_concurrency`):
  ```dart
  on<CounterEvent>((event, emit) => switch (event) { Increment() => _increment(emit), Decrement() => _decrement(emit) }, transformer: sequential());
  ```
- Rust: Sequential = one `tokio::sync::Mutex<()>` per controller; `handle` does `let _guard = self.lock.lock().await;` (tokio's mutex is fair/FIFO, so call order is preserved). Droppable = `let Ok(_g) = self.lock.try_lock() else { return None };`. Alternative that mirrors bloc: one `mpsc::UnboundedReceiver<Event>` loop in one spawned task with `while let Some(ev) = rx.recv().await { match ev { .. }.await }`, which is inherently sequential and a single queue; droppable = `try_recv`-drain or busy flag. Crates: `tokio` 1.54.1 (updated 2026-10-21). Note the stale-queue-guard issue (re-check data after acquiring the lock) carries over unchanged.

## One recipe for states
- Every action is the same few lines; the data travels through all four states, only the variant tells what is happening. Example `AuthState` (Dart, freezed `sealed`, `const AuthState._();`):
  - `idle({required User user}) = Auth$IdleState` "Nothing is running."
  - `processing({required User user}) = Auth$ProcessingState` "An action is running; user is still what the screen shows."
  - `successful({required User user}) = Auth$SuccessfulState` "The action finished; user is its result."
  - `error({required User user, required Object error}) = Auth$ErrorState` "The action failed; user is unchanged."
  - getter `bool get isAuthenticated => user is AuthenticatedUser;` ("A flag is a getter over the data, not a state of its own").
  - Naming pattern: freezed variant class `<Feature>$<Name>State`, e.g. `Auth$IdleState`, `ProductsState.idle(...) = Products$IdleState`.
- `signIn` recipe:
  ```dart
  void signIn(String login, String password) => handle(
    () async {
      setState(AuthState.processing(user: state.user));
      final user = await _repository.signIn(login, password);
      setState(AuthState.successful(user: user));
    },
    error: (error, stackTrace) async => setState(AuthState.error(user: state.user, error: error)),
    done: () async => setState(AuthState.idle(user: state.user)),
  );
  ```
  Handler semantics: body sets `processing`, awaits repository, sets `successful`; `error:` builds `error` from the data the screen shows now (every error, a wrong password or a bug, comes here AFTER the controller observer has seen it; `ErrorUtil` keeps expected ones out of the crash reporter); `done:` returns to `idle` whether success or failure. The body has no `try`.
- Bullets:
  - A field declared in every variant (`user`, `data`) is on the union itself: `state.user` works in any state; no `switch` just to read data.
  - Adding `signOut` or `refresh` adds no state: same recipe with a different repository call.
  - State-per-event multiplies with every event; the four do not.
  - Several values travelling together are ONE data class (`ProductsData` in the paginated example), not separate fields on each variant.
  - An action without data (a deletion) uses the same four states with no data field.
  - **An error that must stay on screen** (first load failed, shown in place of the list with a retry) is part of the DATA, not a state: `ProductsData.error`, set in `error:`, cleared by the next successful load (which builds fresh data). The `error` state still passes for the listener (SnackBar for a failed page); the `idle` that follows keeps the error in its data, and the builder shows the error view while there are no rows (see `products_controller.dart`, `products_list_widget.dart`). A screen never keeps a failure only in its own `State`, a `ValueNotifier` or a SnackBar.
- Rust:
  ```rust
  #[derive(Clone, Debug)]
  enum AuthState { Idle{user:User}, Processing{user:User}, Successful{user:User}, Error{user:User, error:Arc<AppError>} }
  impl AuthState { fn user(&self)->&User{..} fn is_authenticated(&self)->bool{..} }
  async fn sign_in(&self, login:String, pw:String) -> Option<()> {
      self.handle(|| async {
          self.set(AuthState::Processing{user:self.user()});
          let user = self.repo.sign_in(&login,&pw).await?;
          self.set(AuthState::Successful{user}); Ok(())
      }, |err| self.set(AuthState::Error{user:self.user(), error:Arc::new(err)}),
         || self.set(AuthState::Idle{user:self.user()})).await
  }
  ```
  Use `thiserror` 2.0.21 for `AppError`. A `data()` accessor on the enum replaces "declared in every variant". Error-stays-on-screen = `data.error: Option<Arc<AppError>>`.

### Cached data first, then fresh
- `processing` carries data too, so one action can show cached data at once and the server answer on arrival. `load()`: `setState(processing(data: state.data))`; `cached = await repository.cachedProducts()` (local DB, fast); `setState(processing(data: cached))`; `fresh = await repository.fetchProducts()` (server; repository saves it); `setState(successful(data: fresh))`. `error:` sets `error(data: state.data)` where `state.data` is the cached list if the server failed; `done:` sets `idle(data: state.data)`.
- Bullets: screen shows cached list while a small progress indicator says more is coming (never waits on network); on server failure `error` then `idle` keep the cached list; each `setState` is a new state with current data (never patched in place); cache and server are two repository methods and the CONTROLLER chooses the order and what failure of the second leaves on screen (see architecture rule "What the repository does").
- Rust: Applies as-is. Repository trait: `async fn cached_posts(&self) -> Result<Vec<Post>>` and `async fn fetch_posts(&self, sort, after) -> Result<Page>`. Very relevant to NoSleep feed (on-device cache of the r/nosleep feed, then Reddit JSON).

### Optimistic update
- For edits the server almost always accepts (rename, like, toggle): show new value at once in `processing`, roll back if refused. Code: `late final Profile previous;` declared BEFORE `handle`, assigned by the FIRST line of the body (`previous = state.profile`, before the first `setState`); `setState(processing(profile: previous.copyWith(name: name)))`; `saved = await repository.update(previous.copyWith(name: name))`; `setState(successful(profile: saved))`; `error:` sets `error(profile: previous, error: error)` (the rollback); `done:` sets `idle(profile: state.profile)`.
- Bullets: assigning in the body matters for `Sequential` (queued call starts after the previous one finished) so previous is read when the body starts; `error:` closes over it; `idle` follows with whatever the last state had. Test: `processing` has the new name, `error` and `idle` the old one. `successful` carries what the server returned, NOT the optimistic value (server may normalise: trim, lowercase). The listener shows the failure (SnackBar): a value that silently jumps back reads as a glitch. `Droppable` for a single save button; when every call must apply in order (a like tapped twice) use `Sequential` and build each call from `state`, which holds the previous call's result.
- Rust: `let mut previous = None;` captured by the closures, or return it from the body via a `Cell`/shared `Arc<Mutex<Option<_>>>` read by the error callback; simpler: make `handle` generic over a context value. Applies as-is. NoSleep relevance: upvote/save-post style actions if added.

### Where the error goes
- `handle` runs the action in a guarded zone and catches what it throws. Fixed order: `Controller.observer`'s `onError`, then the action's `error:`, then `done:` (runs whether success or not). The call's `Future` completes normally (body's result, or `null` when the body failed), so the caller has nothing to catch. In `bloc`, `BlocObserver.onError` plays the same role.
- `error:` runs AFTER the observer, not instead: it cannot keep an error out of the log. Only a typed `on X catch` inside the body can; then the error reaches neither `error:` nor the observer. (Checked in pinned `control` source and by test.)
- An error thrown by `error:` or `done:` itself (a failed `setState`) goes to the observer too, and `done:` still runs; no crash. After `dispose`, the body's failure reaches neither `error:` nor the observer (error of a closed controller goes nowhere, as `control` 0.2). `done:` still runs after `dispose`; its `setState` on a disposed controller draws nothing.
- `DroppableControllerHandler` on a busy controller returns `null` without running body, callbacks or observer; a repeated tap is dropped, not an error.
- The widget learns about failure from the `error` state, not from an exception.
- Set `Controller.observer` ONCE at startup to an observer whose `onError` calls `ErrorUtil.logError` (one record per error, state changes logged by TYPES only, never contents); without one, the error is reported nowhere.
- Await every `Future` inside `handle`: an unawaited failing one escapes the body into the zone's handler, which reports it but asserts in debug (points at missing `await`).
- Rust: `handle` returns `Option<T>` (None = failed or dropped). Panics: run the body inside `tokio::spawn` and treat `JoinError::is_panic()` as an error (or `futures::FutureExt::catch_unwind`, futures 0.3.34) to mimic the "guarded zone"; set a `std::panic::set_hook` + `tracing` for unawaited-task panics. "After dispose": check `CancellationToken::is_cancelled()` (tokio-util 0.7.20) before calling observer/`on_error`; `done` still runs but `set` on a closed sender is a no-op (`watch::Sender::send` returns Err when no receivers; ignore). "Await every Future" is enforced partially by `#[must_use]` on futures and clippy `let_underscore_future`; detached `tokio::spawn` inside a body is the Rust analog of an unawaited Future and must be avoided or tracked.

### Expected and unexpected errors
- Not every failure is a bug. Wrong password, taken email, server-rejected value = the feature's answer (user reads and acts). Failed parse, `StateError`, server 500, lost connection (`APIClientException$Network`) = not the promised answer: someone must look. The observer (and crash reporter) is for the second kind only; fed the first, it hides bugs among mistyped passwords.
- Data layer marks the expected kind when it translates an error at the boundary (see repositories rule "Errors"): throws a subtype of `ExpectedException` (`expected_exception.dart` in Examples), e.g. `RejectedException(code: 'wrong_password')`. Decided once, where the server code is read. In a project with `ErrorUtil` the split is made by it; a project with another reporter keeps it and follows the same split (observer sees every error, reporter keeps expected ones out of crash reports); new project starts with the pipeline.
- The action does NOT tell them apart: `error:` sets `error` for every error and the observer gets every error. The screen shows both the same way via `errorText`; `ErrorUtil` writes both to the log and queues only the unexpected for the crash reporter. Tested: an `ExpectedException` and a `StateError` both give processing, error, idle and ONE observer call; with `ControllerObserver` and `ErrorUtil` wired, expected is in the log and not the queue, unexpected is in the queue.
- Lost connection (`APIClientException$Network`), timeout, socket failure are expected too (weeks without internet would fill the queue): log only, never crash reporter.
- Expired session/denied access (`APIClientException$Authorization`) is the authentication middleware's (refresh token or sign out; see dependencies rule "HTTP middleware"). The controller sets `error` as usual; expected too; log, not queue.
- What counts as expected is decided in ONE place, `isExpectedFailure` of the app (`lib/_core/telemetry/expected_failure.dart`; monorepo: `apps/<app>/lib/_core/telemetry/`): network, timeout, socket failure, `APIClientException$Authorization`, server refusal with a code (`RejectedException`), every `ExpectedException`. A new expected kind is added THERE, not in a `catch`.
- Never catch `on Object` in a controller (hides action bugs from the observer). Catch a concrete type only when it needs its own reaction (version conflict the screen resolves, closed period); handled there, not reported.
- With `bloc`: same; every error reaches `onError` (`BlocObserver.onError`), `ErrorUtil` decides there.
- Rust: `#[derive(thiserror::Error)] enum AppError { Network(..), Timeout, Unauthorized, Rejected{code:String, message:Option<String>}, Parse(..), Internal(..) }` plus `fn is_expected(&self) -> bool` as the single `isExpectedFailure` (the one place to extend). `reqwest` 0.13.5 errors map in the repository (`From<reqwest::Error>`: `is_timeout()`/`is_connect()` to Network/Timeout; non-2xx with a Reddit error body to Rejected). Panics and `Internal` = unexpected. Observer writes both to `tracing`; unexpected also to `sentry` 0.49.6 (optional; only if a crash reporter is wanted) or to a local queue. NoSleep concrete: Reddit rate-limit (429), network down, and GitHub issue API validation errors are expected; JSON shape mismatch is unexpected.

Code in this section, each point:
- **Typed catch inside body** (`DraftState` save): body does `setState(processing)`, `try { saved = await repo.save(draft, version: state.data.version); setState(successful(withSaved(saved))) } on VersionConflictException { setState(successful(state.data.withSaved(await repo.latest(draft.id)))) }`; `error:`/`done:` as usual. Point: a conflict is a reaction, not a failure; it reaches neither `error:` nor observer.
  - Rust: `match repo.save(..).await { Ok(s)=>.., Err(AppError::VersionConflict)=>{ let latest = repo.latest(id).await?; .. } Err(e)=>return Err(e) }`.
- **#### Typed `on` with `rethrow`**: `FormState.loadExtras`: `on RejectedException catch (error) { if (error.code != ApiErrorCode.forbidden) rethrow; setState(successful(data: state.data)); }`. Point: `rethrow` hands the rest of the same type to the observer and `error:` as if never caught; it is the same type narrowed by a condition, not "catch everything"; `Error.throwWithStackTrace` not needed.
  - Rust: `Err(AppError::Rejected{code,..}) if code == ApiErrorCode::Forbidden => {..}`, otherwise `Err(e) => return Err(e)`. A match guard is the idiom. Applies as-is.
- **#### A side read that the screen can do without**: (counter, hint, re-read after refusal, list of backups after the new one was made) may be caught as `on Exception catch` or typed `on X catch` (e.g. `RejectedException` and `APIClientException`, so `FormatException` is not swallowed): failures of the CALL, not "everything". Three required conditions: (1) `ErrorUtil.logError(error, stackTrace, hint: '<what was not read>')` (the observer no longer sees it, so the log does; expected stays in log, unexpected also queued); (2) a comment saying why the action is not dropped (screen more important than hint, copy already made) and what stays instead (previous value); (3) an `Error` (a bug) is NOT swallowed: `on Exception` does not catch it, it leaves to observer and `error:`. Example `_unreadCountOrPrevious()` returns `state.data.unreadCount` on failure with `unawaited(ErrorUtil.logError(..., hint: 'unread count was not read'))`.
  - Rust: `match repo.unread_count().await { Ok(n)=>n, Err(e) if matches!(e, AppError::Network(_)|AppError::Rejected{..}) => { report_error(&e, "unread count was not read"); previous } Err(e)=>return Err(e) }`. Bugs = panics/`Internal` not matched. Applies as-is.
- **A read must not live in `error:`**: `error:` only builds a state from what the body collected; a re-read failing there is not covered by the typed `on` and leaves `error:` half done. Do the re-read in the body, in a typed `on X catch` ending with `rethrow`, keep result in a local variable `error:` reads (`fresh ?? state.data`); keep the original refusal in a variable too (`refusal ?? error`): if the re-read fails with a bug, the bug goes to the observer, but the window must still react to the refusal, and the refusal is written to the log with `ErrorUtil.logError(original, stackTrace, hint: 'refusal before the re-read')` when `!identical(original, error)`. Example `_change(String id, Future<void> Function() operation)` with `Record? fresh; ExpectedException? refusal;`.
  - Rust: `let mut fresh=None; let mut refusal=None;` (or a small struct) shared with the error closure via `Arc<Mutex<..>>`/`Cell`; identity check = `Arc::ptr_eq`. Applies as-is; awkward in Rust closures, so prefer a `handle` that passes a mutable `Ctx` to body and error callback.

### An action of two steps
- **Second step is part of the same result** (list after a deletion): ONE `handle` and a local `applied` flag set after the first step succeeded; `error:` reads it. Before it: action failed (`error` with old data). After it: change made, so state is `successful` with old data, and the failed read is its own error (`successful`, then `error(RefreshFailed(error))`); observer still gets the original cause. Example `_change(Future<void> Function() action)`: `processing`; `await action(); applied = true; setState(successful(data: await _repository.list()))`; `error:` `if (applied) setState(successful(state.data)); setState(error(data: state.data, error: applied ? RefreshFailed(error) : error))`; `done:` idle.
  - Rust: `enum AppError { ..., RefreshFailed(Box<AppError>) }`. Applies as-is.
- **Second step is independent** (a hint, re-read of another period): after the first `handle` completes, call a SECOND `handle`; its failure goes to the observer and its own `error` state; nothing swallowed by `try` or `.then(onError:)`. Sequence: processing, successful/error, idle, and again. The screen sees a second `processing` and a second `successful`/`error`. Bind with: `void save(String key) => unawaited(_save(key));` `Future<void> _save(String key) async { var outdated = false; await handle(() async {/*step one*/}, error: (e, st) async { outdated = e is RejectedException && e.code == ApiErrorCode.dataChanged; setState(error..) }, done: ...); if (outdated) await _reread(); }`.
  - `await handle` (result `null` when body failed or call dropped) or a flag set in `error:` links them. With `Sequential`, another caller's action may run BETWEEN the two steps (second does not follow the first immediately). The screen that waited for "one action" now gets two results. If it must wait for both as one (one spinner/message/totals), either the widget holds the first result until the second arrives, or the second step is a controller of its own that the widget starts in parallel and waits for with its own flag.
  - Rust: `async fn save(&self,key)` awaiting `self.handle(..)` then conditionally `self.reread().await`. Note: with the Mutex approach the lock is released between the two `handle`s, same interleaving caveat. Applies as-is.

### Reporting an error
- `ErrorUtil` is the one reporter: `ErrorUtil.logError(error, stackTrace, hint: ...)` for an exception, `ErrorUtil.logMessage(...)` for a failure that did not throw. Existing project with another reporter keeps it; new project starts with the pipeline (see architecture rule "Where the pieces live"). Do not add the pipeline to an existing project unasked.
- Writes the record to the log (`logs.sqlite`, last 10 000 records) and, if unexpected, puts it in the queue for the crash reporter with the last 100 log lines. Expected stays in log.
- Never throws and never calls itself again: a failure of the log or queue goes to the console; so `catch` blocks may call it without a `try`.
- Secrets removed before queue and archive (see security rule "Crash reports"); still never put a token/password/key in a message.
- `print`, `debugPrint`, `developer.log` are not used for errors (reach neither log nor queue); ordinary progress goes through `l` (`l.i`, `l.w`): in the log and archive, not the queue.
- A widget NEVER calls `ErrorUtil`: error comes as `error` state. Callers: the controller observer, the zone and platform handlers, startup, and a `catch` that swallows an error on purpose. A controller does not call it except in a side-read `catch`; `handle` gives every other error to the observer.
- Rust: `pub fn log_error(&AppError, hint:&str)` and `pub fn log_message(..)` in a `telemetry` module: `tracing::error!` + a bounded ring buffer of the last 100 lines + a local log store (`rusqlite` 0.44.0, updated 2026-12-10, or rolling file via `tracing-appender`; `tracing-subscriber` 0.3.23 updated 2026-03-13) + optional `sentry` 0.49.6 for the unexpected queue. Function must not panic and must not recurse (guard with a thread-local re-entrancy flag). Redact secrets (Reddit tokens, GitHub PAT) before storage. Zone/platform handlers = `std::panic::set_hook` plus tokio unhandled-task-panic handling. Applies as-is.

## Testing a controller
- Tested by the sequence of its states. `toStream()` emits every state change FROM the moment it is called (not the current state) and buffers them until the test listens; `dispose` closes it. No bloc_test-style package; `package:test` matchers say more.
- Two canonical tests: (1) `signIn` goes `Auth$ProcessingState`, `Auth$SuccessfulState` (`.having((s) => s.user, 'user', ann)`), `Auth$IdleState` (`isAuthenticated` true) via `expectLater(states, emitsInOrder(<Matcher>[...]))`, with `addTearDown(controller.dispose)`; (2) failed signIn with `FakeAuthRepository(error: StateError('offline'))`: processing, `Auth$ErrorState` (`error` is `isStateError`), idle with `isAuthenticated` false.
- Bullets: `isA<T>().having(feature, description, matcher)` checks one part of a state; nest matchers (`allOf`, `isNotEmpty`, `equals`). Stub the repository with `mocktail` per test (`docs/rules/testing.md`); NEVER mock the controller. Controllers with timers (debounce, polling) run in `fakeAsync`. To check what is reported, set `Controller.observer` to a fake that records `onError` calls and put the old one back with `addTearDown`; count after `emitsInOrder` has seen `idle`, then `await pumpEventQueue()`; an expected and an unexpected failure each leave one call with the same error object. For the crash reporter, set `Controller.observer = const ControllerObserver()` with a configured `ErrorUtil`: expected reaches log not queue, unexpected the queue. A sample controller test checks that an error thrown inside `error:` or `done:` reaches the observer and does not crash. With `bloc`: `bloc.stream` is a broadcast stream that does not buffer, so states emitted before the test listens are lost: start the expectation first, act, then await it (`final expectation = expectLater(cubit.stream, emitsInOrder([...])); cubit.save(...); await expectation;`); a helper hiding this behind a `Completer` completed in `whenComplete` returns normally even when the sequence is wrong; await the expectation itself.
- Rust: `#[tokio::test]` (tokio `macros`, `rt` features) with a subscribed receiver created BEFORE the action; collect transitions into a `Vec<State>` and `assert!(matches!(states[0], State::Processing{..}))`. Fakes for repositories: hand-written `struct FakeRepo` implementing the trait, or `mockall` 0.15.0 (updated 2026-06-28). Timers/debounce: `tokio::time::pause()` + `advance()` (needs tokio feature `test-util`) replaces `fakeAsync`. Helper crates: `tokio-test` 0.4.6, `rstest` 0.29.1, `insta` 1.49.0 (snapshot of state sequences, optional). `pretty_assertions` 1.4.1 last updated 2024-09 (over 12 months: flag, still widely used, optional). Never mock the controller; mock the repository trait. Observer fake = `Mutex<Vec<ErrorRecord>>` swapped via a test-only injectable (avoid a global `OnceLock` that cannot be reset: make the observer an injected `Arc<dyn Observer>` per controller, defaulting to the global).

## Creating a controller for a screen
- A controller is built synchronously and loads in the background: the screen opens at once showing `processing`, then `idle` with data. Nothing is awaited before the screen appears.
- Config widget: create in `initState` with `DependenciesScope.of(context).productsRepository` and `..load()`; dispose in `dispose` (`_controller.dispose()`).
- Modal route (search, sheet): build the controller where the route opens, hand it to the route, dispose when the route closes however it closes: `ProductSearchController(...)..load(); showSearch(...).whenComplete(controller.dispose).ignore();`.
- Bullets: the function that opens a screen is not `async` (user taps, screen appears; awaiting a factory first leaves them looking at the old screen); `whenComplete` disposes whether the route completed or failed, `.ignore()` keeps an error out of the widget (opening a route must not fail; a controller's own errors go to its observer via `handle`, never to the widget that opened it); `async`/`await` followed by `close()` is the bug this replaces (when `showSearch` throws or `context.mounted` returns early, the controller is never disposed); passing a controller to the route via constructor is fine: the route does not own it, the code that opened the route does.
- Rust: ownership model replaces dispose bugs: make the controller `Drop` cancel its tasks (`tokio_util::sync::DropGuard` from `CancellationToken::drop_guard()` or `JoinHandle::abort` in `Drop`), so owning it in the screen struct disposes it automatically when the screen is removed, "however it closes". Spawn the initial `load()` as a detached-but-cancellable task, never `.await` before showing the screen. Applies as-is plus `Drop` replaces `whenComplete(dispose)`.

## Controller patterns

### Single responsibility
- Every feature folder and controller has ONE domain responsibility; a responsibility is a domain concern, not a single function. An `AuthenticationController` with `signIn`, `signOut`, `checkToken` is fine (all answer "is this user authenticated?"); splitting into three features is over-engineering.
- Split when two things have independent UI state machines or no logical domain connection. Quick replies example = three features: `example_list/` ("provide the reactive list to the UI"), `example_creation/` ("manage the create/edit form lifecycle (processing, successful, error)"), `example_deletion/` ("manage the delete confirmation lifecycle (processing, successful, error)").
- Why: the creation form and the deletion dialog each need their own processing/successful/error; one shared controller would let an in-progress deletion overwrite the form's state and break `PopScope`. The list (watching a stream) has no state overlap with either mutation.
- Rust: Applies as-is: separate controller struct per concern. NoSleep mapping suggestion (not in the rules, derived): `FeedController` (Sequential, sorts: 4 modes), `SubredditSearchController` (Sequential + debounce), `ArticleController` (Sequential), `CommentsController` (comment tree), `BugReportController` (Droppable, GitHub issue submit).

### Mutation features (creation, deletion)
- Folder layout:
  ```
  feature_name/
  ├── data/feature_name_repository.dart       (interface + impl)
  ├── controller/feature_name_controller.dart (freezed states + handle())
  └── widgets/
      ├── feature_name_config_widget.dart     (InheritedWidget scope + static factory)
      └── feature_name_dialog_widget.dart     (form / confirmation UI)
  ```
- Controller uses `DroppableControllerHandler` so duplicate taps are dropped. Templates: `example_creation_controller.dart`, `example_deletion_controller.dart`, repository interfaces in `example_mutation_repositories.dart` (see Examples). `ExampleCreationController extends StateController<ExampleCreationState> with DroppableControllerHandler`; `save({required String title, required String content, Example? existing})` in `handle` with processing/successful/error/idle. "Use `SequentialControllerHandler` for load/watch."
- Config widget owns controller lifecycle and exposes a static factory so callers need one line: `ExampleCreationConfigWidget.showCreationDialog(context, {Example? existing})` which calls `showDialog<void>(context, builder: (ctx) => ExampleCreationConfigWidget(builder: (_) => ExampleCreationDialogWidget(existing: existing)))`.
- Dialog widget closes itself with `StateConsumer` (listener: `if (newState is ExampleCreation$SuccessfulState) Navigator.pop(context);`) and blocks dismissal mid-flight with `PopScope(canPop: state is! ExampleCreation$ProcessingState, child: AlertDialog(...))`.
- Calling sites: `ExampleCreationConfigWidget.showCreationDialog(context);` `(context, existing: example)`; `ExampleDeletionConfigWidget.showDeletionDialog(context, example);`.
- Naming: feature folders `<feature>/{data,controller,widgets}`; files `<feature>_repository.dart`, `<feature>_controller.dart`, `<feature>_config_widget.dart`, `<feature>_dialog_widget.dart`; classes `<Feature>Controller`, `<Feature>State`, `<Feature>ConfigWidget`, `I<Feature>Repository`.
- Rust: crate/module layout `feature_name/{data.rs (trait + impl), controller.rs, view/ (config + dialog)}`; trait `trait ExampleCreationRepository: Send + Sync { async fn save(...) -> Result<Example> }` (native `async fn` in traits for generics; `async-trait` 0.1.92 if you need `dyn`). "Config widget with static factory" = a `fn open_creation_dialog(ctx, existing)` free function in the toolkit layer that constructs the controller, owns it in the dialog struct and drops it on close. Closing on `Successful` = view reacts to the transition event. Applies as-is.

### Rules (patterns)
- Group by domain concern, not function count.
- Create and update may share one feature when they write the same record; the create-vs-update decision belongs in the REPOSITORY, not controller or widget.
- Split when UI states are independent: if two operations each show their own processing/successful/error at once or to different widgets, they need separate controllers and features.
- Config widgets own the controller lifecycle: created in `initState`, disposed in `dispose`, nowhere else.
- Static factory methods on config widgets keep wiring internal and give callers a one-line API.
- `DroppableControllerHandler` for mutations, `SequentialControllerHandler` for load/watch.
- `PopScope(canPop: state is! ...ProcessingState)` on every dialog with an async operation.
- Rust: all Applies as-is; "config widget owns lifecycle" = the screen struct owns the controller (`Drop` disposes).

### Filters and reloading
- The widget owns its filters, merges them into one `Listenable`, and asks the controller to reload when any changes. Code: `ValueNotifier<SortOrder> _sort`, `ValueNotifier<bool> _inStock`, `late final Listenable _filters = Listenable.merge([_sort, _inStock]);` `initState`: `_filters.addListener(_reload); _reload();` `_reload() => _controller.load(sort: _sort.value, inStockOnly: _inStock.value)`; `dispose`: `removeListener(_reload)`, dispose each notifier. `Listenable.merge` adds listener to each notifier and removes it from each; owns nothing, so notifiers still disposed one by one.
- Rust: relevant to NoSleep's 4 sort modes. Filter struct `FeedQuery { sort: Sort, .. }` held in the view; on change (egui: compare to previous frame's value; iced: `Message::SortChanged(s)` then `return self.feed.load(self.query.clone())` as a `Task`; dioxus: `use_effect`/`use_resource` keyed on the signal; slint: `changed` callback; gpui: `cx.observe`) call `controller.load(query)`. Sequential handler ensures a quick sort switch is applied in order (last wins). Applies as-is.

### Multiple controllers in one feature
- Split a feature's controllers when async operations need different handlers (`Droppable` vs `Sequential`) or keep independent state that must update simultaneously without one overwriting the other. Layout: `call/controller/{call_controller.dart, call_media_controller.dart, call_members_controller.dart}`.
- Business logic components do not depend on each other: the layer above (widgets) or below (a repository) connects them. A controller that picks a photo does not get the user controller to update the avatar (tomorrow it would also get analytics; every controller would know half the app). The widget takes the photo from the first controller's `successful` state and passes it to the second: `userController.updateAvatar(photo)`.
- When one controller depends on another's state there are two ways, and a controller NEVER receives another controller: (1) through the widget (listens to first via `addListener`/`listener` of `StateConsumer`, calls second); (2) through the repository (first writes through a repository; second watches a `Stream` of the same repository and updates itself; see architecture "Single source of truth").
- `CallMediaController` is `Droppable` (rapid taps dropped); `CallController` is `Sequential` (join and leave never interleave). One shared controller would force one strategy on all three.
- Rust: way (2) = repository exposes a `tokio::sync::watch::Receiver<T>`/`broadcast::Receiver<T>`; second controller subscribes. Way (1) = view-layer glue. Applies as-is.

#### Coordination rule
- Controllers in the same feature never import or depend on each other. The widget layer coordinates with a listener method or the `listener` of `StateConsumer`. Config widget code: `initState` creates the three controllers, `_wasInCall = _callController.state.inCall; _callController.addListener(_onCall);` `_onCall()`: `final inCall = ...; if (_wasInCall && !inCall) { _callMembersController.reset(); _callMediaController.reset(); } _wasInCall = inCall;` `dispose`: dispose all three (created here, disposed here; `dispose` drops `_onCall` with other listeners).
- Bullets: listen with a METHOD never a closure (see widgets rule "Listeners and dispose"); a listener on a controller the widget did not create is removed in `dispose`. React to a TRANSITION not a state: every four-state action ends in `idle` and a controller notifies on every `setState`, so `if (state is Call$IdleState)` runs after every action, not once; compare previous and current (a field like `_wasInCall`, or `oldState`/`newState` from `StateConsumer`'s `listener`). The listener forwards the fact; the controller decides whether it matters (`reset()` on a controller with nothing to reset does nothing; widget does not check).
- Rust: store `prev` in the view and compare each notification; with `broadcast` events carry `(old,new)`. Listener removal = drop the `Receiver`/abort the forwarding task (RAII, no `removeListener` bug class). Applies as-is.

#### Coordinating app-wide controllers
- Two app-wide controllers (auth and cart, built at startup in `Dependencies`) have no config widget; a small widget placed once above the screens (in `MaterialApp.builder` or around the root) does it and returns its child unchanged: `AuthCartSync extends StatelessWidget` with `auth`, `cart`, `child`; `StateConsumer<AuthController, AuthState>` with `listener: (context, controller, oldState, newState) { if (!oldState.isAuthenticated && newState.isAuthenticated) cart.load(); if (oldState.isAuthenticated && !newState.isAuthenticated) cart.clear(); }`, `buildWhen: (_, _) => false`, `child: child`.
- Bullets: `StateConsumer` with no `builder` returns its `child`; `buildWhen` false prevents rebuild; it adds/removes its listener itself. The check is on the TRANSITION (`!old && new`): auth passes `processing`, `successful`, `idle` while signed in (token refresh, profile reload), a plain `newState.isAuthenticated` would reload the cart on each. Widget test: one `load` on sign-in, none on a later authenticated-to-authenticated action. Controllers come through the constructor (from `DependenciesScope.of(context)`), not read inside the listener.
- Rust: a single "sync" task spawned at startup in `main`/app init: `tokio::spawn(async move { let mut prev = auth.state(); while let Ok(ev) = rx.recv().await {..compare prev/new..} })`, owned (and aborted) by the app root. Not needed for NoSleep unless it adds auth (r/nosleep reading is anonymous; GitHub bug report may use a PAT/proxy). Applies as-is.

## Paginated controllers
- Every paged list follows ONE shape; copy it rather than inventing a variant (differences between hand-rolled paginators are where silent bugs live).

### Rules (pagination)
1. **The cursor lives in the state, never in a controller field.** `page` and `hasMore` are fields of the data every state carries (`ProductsData`). A mutable `int _page` on the controller can be advanced past a page that failed, leaving a permanent invisible hole.
2. **Everything the controller depends on arrives through the constructor**: repository, page size, pagination util, initial filter. A dependency built inside cannot be substituted in a test or varied per screen.
3. **`page` in the data is the NEXT page to request**, not the one just loaded. `LocalPaginationUtil.checkIsListHasMorePageInt` computes it. Util at `lib/_core/utils/local_pagination_util.dart`; infers "has more" from page fullness: full page (length == `limitInPage`) means probably another page, short page means the end. No server `total` required; keep `total` in state only if the UI shows a count.
4. **Two methods, never one**: `load(...)` fetches page 1 and resets the state; `paginate(...)` appends next page. Both through the same `SequentialControllerHandler` so they never interleave and a second page request arriving mid-flight runs instead of being dropped. NEVER `Droppable` here: a `load` for a new filter or a pull-to-refresh arriving while a page loads would be dropped and the list would keep the old filter's rows with nothing telling the user. Sequential runs it after the page and its fresh page 1 replaces the rows. (The `hasMore` guard and the widget's `isProcessing` check keep repeated scroll events from queueing pages.) **The guard goes in two places**: `if (!state.data.hasMore) return;` before `handle` (so a scroll event does not queue an unneeded page) AND as the first line of the body after reading data, before `processing` (a `Sequential` call waiting in the queue is checked against the data of when it was made, not when it runs: a `load` ahead of it may fail and reset data to "no page", or a `page!` in the body would crash). The body returns before any state; `done:` still gives one lone `idle` with the same data (an `idle` over an `idle`, harmless; a test checks the error stays and no page is read).
5. **The async controller stays query-stateless.** No `_query`, `_from`, `_storeUid` fields. Active query and filters live in a `ChangeNotifier` data controller under `widgets/controllers/`; the config widget reads them and passes them to `load(...)`/`paginate(...)` on EVERY call. App-global scope values such as `store_uid` are not passed at all: the repository reads them. Echoing the active query in the data is a display concern and fine; storing it as a mutable controller field is not.
- Rust: Applies as-is. `struct PageData { items: Arc<Vec<T>>, page: u32, has_more: bool, total: u32, query: String, error: Option<Arc<AppError>> }`. NoSleep note: Reddit uses cursor pagination (`after` fullname), not page numbers; replace `page: int` with `after: Option<String>` (cursor lives in the state, "next to request", same rules) and `has_more = after.is_some()` instead of the page-fullness heuristic (the `LocalPaginationUtil` idea is still usable as a fallback). The two-place guard is critical with a Mutex queue.

### Template
- Files: `products_controller.dart` (state, `load`, `paginate`), `products_repository.dart` (returns page and server total as a record, `typedef ProductsPage = (List<Product> products, int total)`), `local_pagination_util.dart`, `product.dart`, `products_data_controller.dart`, `products_list_widget.dart`. `paginate`'s `hasMore` guard is what makes repeated bottom-of-list scroll notifications safe.
- Code `loadMore(SalesFilter filter)`: guard 1 `if (!state.data.hasMore) return;` then `handle(() async { if (!state.data.hasMore) return; /*2*/ setState(processing(data: state.data)); /*read page, append, successful*/ }, error: ..., done: ...)`.
- Rust: `async fn paginate(&self, q: Query)` with the same two guards. Tuple record = Rust tuple `type ProductsPage = (Vec<Product>, u32)` or a small struct. Applies as-is.

### Convenience getters on the state
- Put shared accessors on the sealed state, not the controller (`allCustomers`, `selectableCustomers`). Add `const XxxState._();` to the union to carry methods. Every variant carries the same data field so a getter just reads it: `List<Product> get products => data.products; bool get hasMore => data.hasMore;`. Give a getter a different name from the data's fields when it computes across them (`allCustomers` reads `customers`).
- Rust: `impl PostsState { fn posts(&self)->&[Post]; fn has_more(&self)->bool }` over `self.data()`. Applies as-is.

### Triggering `paginate` from the widget
- Widget fires `paginate()` from a `ScrollController` near the bottom of the list, guarded by `controller.isProcessing` (exposed by `SequentialControllerHandler`) so a burst of scroll notifications starts one fetch. Footer spinner while `hasMore`.
- Filter lives in the data controller; config widget owns both controllers and passes the filter each call. `ExampleDataController with ChangeNotifier { int? _filterId; int? get filterId; void setFilter(int? value) { if (_filterId == value) return; _filterId = value; notifyListeners(); } }`; config widget: `void load() => controller.load(filterId: dataController.filterId); void loadMore() => controller.paginate(filterId: dataController.filterId);`. Point: setter early-returns when unchanged (no needless reload).
- Rust: `fn is_processing(&self)->bool` exposed by the handler (a `AtomicBool`/`mutex.try_lock().is_err()`). Scroll trigger per toolkit: egui `ScrollArea::show_rows`/`show_viewport` and check `viewport.max.y >= content_height - 200`; iced `scrollable::on_scroll` (gives `Viewport`); dioxus `onscroll` event or `IntersectionObserver` via eval; slint `ListView` `viewport-y` change callback or `scrolled` event; gpui `uniform_list` scroll handle. Applies as-is.

### Non-paginated lists
- An endpoint that truly returns one fixed or capped list (small summary feed, hard top-N with no page controls) does not use this pattern: fetch in one `load()`, render, no `paginate()`. When in doubt, add pagination (most list endpoints accept `page`/`page_size`).
- Rust: Applies as-is. NoSleep: subreddit search results may be capped; comments tree is one load (Reddit "more" children need an extra call; treat as expand-on-demand, see gaps).

### Refinements, where the screen earns them
- **Rows stay through everything**: `load` and `paginate` both set `processing` with current data, so the list stays on screen while a page loads; spinner only when there are no rows yet. A screen that must blank on a new search passes `const ProductsData()` instead.
- **A failed page keeps rows and cursor**: `error` carries data unchanged, so the same page is requested again on the next scroll or from the retry the listener shows. The listener MUST show the failure: a list that silently stops growing reads as the whole list.
- **Appended pages are deduplicated by id**: offset pages of a changing list overlap (a row added on the server pushes page 1's last row onto page 2, so it arrives twice). `paginate` merges by id (`_append` in `products_controller.dart`): a row already shown is replaced where it stands by its newer copy, new ids appended at the end. Do not `sort()` the merged list unless the screen's order differs from the server's. A cursor-based API (`after: lastId`) does not overlap; dedupe anyway, it costs one map.
- **Echo the active filter/query in the data** when the app bar must show how many facets are on; the controller still takes the initial one through its constructor.
- Rust: dedupe-by-id preserving first position = `indexmap::IndexMap<Id, T>` (indexmap 2.14.2, updated 2026-09-05; `insert` on an existing key keeps position and replaces value, exactly the Dart map-literal behavior) then `.into_values().collect()`. Reddit cursor pagination can still repeat stickied or reshuffled posts, so keep this for the feed. Applies as-is.

## Examples (whole files; each with its point)

### `expected_exception.dart`
- `abstract base class ExpectedException implements Exception` (const ctor): "A failure the feature expects as an answer, not a bug": the data layer throws a subtype at the boundary; a controller sets its `error` state; `ErrorUtil` logs it but keeps it out of the crash reporter. Lives in `packages/api_client/lib/src/expected_exception.dart`.
- `final class RejectedException extends ExpectedException`: `const RejectedException({required this.code, this.message})`; `code` = server's reason (`wrong_password`, `email_taken`); `message` = sentence for the user in their language when server sent one; `toString() => 'RejectedException($code)'`. `errorText` picks text by `code` or shows `message`.
- Rust: `AppError::Rejected { code: String, message: Option<String> }` plus `is_expected()`. A marker trait is unnecessary; an enum with `fn is_expected(&self)` is the idiom. Applies as-is.

### `example_creation_controller.dart`
- Four freezed states each carrying `Example? example` (null before first save); `error` also `required Object error`; class names `ExampleCreation$IdleState` etc. `final class ExampleCreationController extends StateController<ExampleCreationState> with DroppableControllerHandler` with ctor `({required this._repository, super.initialState = const ExampleCreationState.idle()})` (private named parameter; initial state injectable for tests) and `save(...)` recipe. Comments: a rejected value is an answer, shown here, ErrorUtil keeps it out of the crash reporter; the observer has seen it before the callback runs.
- Rust: `ExampleCreationController::new(repo, initial: Option<State>)`; `Droppable`. Applies as-is.

### `example_deletion_controller.dart`
- Same four states but no data (`idle()`, `processing()`, `successful()`, `error({required Object error})`); `ExampleDeletionController with DroppableControllerHandler`; `delete(int id)` uses `const` states. Its own controller because its state is independent from the creation form.
- Rust: unit-data variants: `enum DeletionState { Idle, Processing, Successful, Error{error:Arc<AppError>} }`. Applies as-is.

### `example_deletion_dialog.dart`
- `ExampleDeletionDialog extends StatelessWidget(controller, exampleId, onSuccessfullyDelete)`: `StateConsumer` listener `switch (newState)`: `Successful` calls `onSuccessfullyDelete?.call()` then `Navigator.pop(context)` ("Called before the dialog closes, so the parent screen can reload"); `Error` shows `SnackBar(content: Text('Could not delete it'))` (text literal only to keep template self-contained: use `Localization.of`); `Idle || Processing` break. Builder: `PopScope(canPop: state is! ExampleDeletion$ProcessingState, child: AlertDialog(...))` with both buttons `onPressed: null` while processing (Cancel pops; Delete calls `controller.delete(exampleId)`).
- Rust: dialog view struct with the same three behaviors; buttons disabled while `Processing`. Applies as-is; the "dialog closes itself on Successful" = view reacting to the transition event.

### `example_mutation_repositories.dart`
- `abstract interface class IExampleCreationRepository { Future<Example> save({required String title, required String content, Example? existing}); }` ("Create versus update is decided here, not in the controller or the widget") and `IExampleDeletionRepository { Future<void> delete(int id); }`. Naming: `I<Name>Repository`.
- Rust: `trait` with `Send + Sync`; hold as `Arc<dyn Trait>`. Applies as-is.

### `local_pagination_util.dart`
- `class LocalPaginationUtil { const LocalPaginationUtil(); int checkIsListHasMorePageInt({required list, required page, required limitInPage}) => list.length >= limitInPage ? page + 1 : page; bool checkIsListHasMorePageBool({required list, required limitInPage}) => list.length >= limitInPage; }`. Note: `>=` not `==`.
- Rust: two pure fns / a unit struct. For Reddit prefer the `after` cursor (see pagination). Applies as-is.

### `product.dart`
- `@immutable class Product { const Product({required this.id, required this.name}); final int id; final String name; }`. Point: plain immutable model; the feature's own model, not a DTO.
- Rust: `#[derive(Clone, Debug, PartialEq)] struct Product { id: u64, name: String }`.

### `products_controller.dart`
- `ProductsData` (freezed `abstract class`): `products` (default `[]`), `page` (default 1, the NEXT page), `hasMore` (default true), `total` (0), `query` ('' active search term), `Object? error` (error of last failed load kept to show in place of the list). `ProductsState` sealed with `const ProductsState._();` four variants (`idle` has `@Default(ProductsData()) data`; others `required data`; `error` adds `required Object error`), classes `Products$IdleState` etc., getters `products` and `hasMore`.
- `ProductsController extends StateController<ProductsState> with SequentialControllerHandler`; ctor injects `_productsRepository`, `_localPaginationUtil = const LocalPaginationUtil()`, `_limitInPage = 50`, `initialState`.
- `load({String query = '', int? categoryId})`: processing(current data) -> repository page 1 (`(items, total)` destructured record) -> `successful(data: ProductsData(products: items, page: _nextPage(items,1), hasMore: _hasMore(items), total: total, query: query))` (FRESH data, which clears the error); `error:` keeps error in data: `state.data.copyWith(error: error)` then `error(data: data, error: error)`; `done:` idle. Rows stay on screen meanwhile.
- `paginate(...)`: `final current = state.data; if (!current.hasMore) return;` (guard 2) -> processing(current) -> repo page `current.page` -> `successful(current.copyWith(products: _append(...), page: _nextPage(next, current.page), hasMore: _hasMore(next), total, query, error: null))`; `error:` `error(data: state.data, error)` (state is still `processing(data: current)` so rows and cursor stay); `done:` idle.
- `_append`: `<int, Product>{for p in current: p.id: p}` then assign each next by id; `.values.toList(growable: false)` (map literal keeps insertion order; reassigning a key keeps position).
- Rust: `IndexMap` for `_append` (see above). Make `load` and `paginate` both call `handle` on the same Mutex. Applies as-is.

### `products_data_controller.dart`
- `ProductsDataController with ChangeNotifier { int? _filterId; int? get filterId; void setFilter(int? value) { if (_filterId == value) return; _filterId = value; notifyListeners(); } }`. "The active filter lives here, not in the async controller."
- Rust: a `struct` in the view layer; `set_filter` returns whether changed. Applies as-is (egui: a field; iced: model field; dioxus: `Signal<Option<i32>>`).

### `products_list_widget.dart`
- `ProductsListWidget(controller, onLoadMore, onRetry)`; `_onScroll`: `if (!hasClients) return; if (position.pixels < position.maxScrollExtent - 200) return; if (widget.controller.isProcessing) return; widget.onLoadMore();` (200 px threshold). `StateConsumer` listener: `if (newState is! Products$ErrorState || newState.products.isEmpty) return;` shows SnackBar 'Could not load the products' with 'Try again' action = `onRetry` (a failed page: show with retry; failed FIRST load has no rows, so the builder shows the error in place of the list). Builder: if `products.isEmpty && state is Products$ProcessingState` -> centered spinner; if `products.isEmpty && state.data.error != null` -> column with message and 'Try again' button; else `ListView.builder` with `itemCount: products.length + (state.hasMore && products.isNotEmpty ? 1 : 0)` and a spinner row at the end. `onRetry`: "page 1 without rows, the next page with them". Disposes: removes scroll listener then disposes controller.
- Rust: same 3 builder branches in any toolkit: loading-empty spinner, error-empty with retry, list with footer spinner; retry chooses `load` when empty else `paginate`. Applies as-is. egui: `ScrollArea::vertical().show_viewport`; virtualization needs `show_rows` (fixed height) or manual windowing for variable-height rows (feed cards, comment tree).

### `products_repository.dart`
- `typedef ProductsPage = (List<Product> products, int total);` `abstract interface class IProductsRepository { Future<ProductsPage> products({String? query, int? categoryId, required int page, required int pageSize}); }`; "[page] is 1-based"; "App-global scope values (selected store, active organisation) are read by the implementation itself, not passed down by widgets."
- Rust: `async fn products(&self, query: Option<&str>, category: Option<u32>, page: u32, page_size: u32) -> Result<(Vec<Product>, u32), AppError>`. Applies as-is.

---

# PART 2: bloc.md

## Front matter and scope
- name `bloc`; description: blocs with `package:bloc`: one file per bloc, one sealed event and one `on<>` with a switch, global sequential queue, four states all carrying data, errors through `addError` and `BlocObserver`, config widgets, coordination in widgets, testing states.
- This is the state-management rule of a project using `package:bloc` (`flutter_bloc`). A project uses ONE state package: `control` follows `controllers.md`; a bloc project follows `bloc.md` and has only one of the two in `docs/rules/`. Ideas are the same; code differs. Mapping of terms: "controller" -> "bloc"; `StateConsumer` -> `BlocBuilder`/`BlocListener`; `Controller.observer` -> `Bloc.observer`; `handle(...)` -> the handler recipe; other rules' section names map to this file's ("Paginated controllers" is "Paginated blocs"); a bloc project has no `controllers.md`.
- Rust: choose the controller model (Part 1) as the baseline for NoSleep; the bloc variant maps to an actor/event-loop (`mpsc` + one `match`). Both are expressible; pick one, not both.

## Rules
1. **One file per bloc**: `lib/<feature>/bloc/<feature>_bloc.dart` holds event, state and bloc with `part '<feature>_bloc.freezed.dart';`. Events and states are freezed `sealed` classes. No separate `_event.dart`/`_state.dart`, no `part of`.
   - Rust: one module file `feature/bloc.rs` with `enum Event`, `enum State`, `struct Bloc`. Applies as-is.
2. **Naming**: event variants PRIVATE `_<Feature>$<Name>Event`; state variants PUBLIC `<Feature>$<Name>State`. A `///` comment on every event, state and handler.
   - Rust: events `pub(crate)`/private enum variants; states public; doc comments `///`. Applies as-is.
3. **One handler per bloc**: `on<FeatureEvent>((event, emit) => switch (event) {...})`, one case per variant, each calling `Future<void> _<feature>$<name>Event(event, emit)`. Never several `on<E>` (each its own queue, event types overlap on shared state). Handlers return `Future<void>`, never `void ... async`.
   - Rust: a single `async fn handle_event(&mut self, ev: Event)` with `match ev {...}` driven by ONE `while let Some(ev) = rx.recv().await` loop. `async fn` always returns a future, so the `void async` bug cannot exist. Applies as-is.
4. **Startup**: `Bloc.transformer = sequential()` (`bloc_concurrency`) and `Bloc.observer` set in the FIRST startup step, before any bloc is created (a bloc copies `Bloc.transformer` at construction). A bloc whose every event is a mutation whose repeat is a mistake (create, save, delete, pay) sets `transformer: droppable()` on its one `on<>`; no other per-handler transformers.
   - Rust: sequential is the default by construction (single receiver loop). Droppable = on receive, `if busy {skip}`: since the loop is single-task, "drop while busy" needs a separate `try_recv`-drain after finishing, or a front-end `AtomicBool` guard before `send` (or use `mpsc::channel(1)` + `try_send` which fails when full). Install the observer in `main` before constructing controllers (`OnceLock::set`).
5. **States**: the same four in every bloc; every one carries the bloc's data; `error` also the error object. No state per event or step. See "One recipe for states".
6. **Handler recipe** (the only place a bloc catches `Object`): `try` happy path (`processing`, repository, `successful`), optional typed `on X catch` for own reaction, `on Object catch` that calls `addError(error, stackTrace)` and emits `error`, `finally` emits `idle`.
   - Rust: `let r = async { ... }.await; if let Err(e) = r { observer.on_error(&e); emit(Error{..}) } emit(Idle{..})`. Applies as-is.
7. **`error` is a moment**: `idle` follows at once. Widgets show the message from a `BlocListener` (SnackBar, banner with retry); builder renders data. An error that must stay on screen is part of the data, not a state.
8. **A bloc has nothing of the UI**: no `BuildContext`, `TextEditingController`, `FocusNode`, `PageController`, `ScrollController`, `GlobalKey`, widget, `Color`, `ThemeMode`, theme colors, SnackBar/toast, navigation, `.tr()`/display text. Imports `package:bloc` and `package:meta`, not `flutter_bloc` or `material_ui`. See "No UI in a bloc".
9. **Events carry data only**: no callbacks (`onMessage`, `onDone`, `popUp`), no `Future`s to await, no repositories/databases/controllers. Widget learns result from next state.
   - Rust: events are plain `enum` data, `Clone + Send`; no `oneshot::Sender` reply channels in events (that would be the callback anti-pattern); results come back through state.
10. **Synchronous UI state** (form fields, selected tab, checkbox, list/grid switch, picked images before saving) lives in the widget: `ValueNotifier` or `ChangeNotifier` data controller. A bloc is for work that is async and can fail. NO `Cubit`.
11. **Immutability**: every change builds a new list (`List.of`, `[...a, ...b]`) and new model (`copyWith`); never `list.add`, `list.clear`, `item.qty = ...` on something a state holds. A bloc has no field holding data (`_currentState`, `_model`): data lives in `state`. See "Immutable data".
    - Rust: ownership gives this mostly for free if states hold `Arc<Vec<T>>` and mutation goes through `Arc::make_mut`/rebuilding; never keep `Arc<Mutex<Vec<T>>>` inside a state.
12. **Guards first**: a guard that makes the event pointless stands first in the handler, before `try` (`if (!state.data.hasMore) return;`). A guard on `processing` (`if (state is ...Processing) return;`) does nothing under the one sequential queue (the next event starts after the previous ended, so state is never `processing` there). See "Double taps".
13. **Blocs never know each other**: no bloc in another's constructor or event, no `stream.listen` on another bloc inside a bloc. Widgets connect them with a `BlocListener` or a subscription in the config widget.
14. **No self-chaining**: a bloc does not `add` events to itself to chain work (an added event goes to the END of the queue); do both steps in one handler. Exception: a stream the bloc subscribed to (see "Streams in a bloc").
15. **Screen's bloc lifecycle**: created in the config widget's `initState`, gets its first event there, given to the subtree with `BlocProvider.value`, closed in `dispose`. A bloc passed in through the constructor is used and NOT closed.
16. **`close()`** cancels the bloc's subscriptions and timers and then returns `super.close()`; no I/O, no saving, no early `return` before `super.close()`.
    - Rust: `Drop` plus `CancellationToken` (tokio-util 0.7.20); no async in Drop; the receiver loop ends when the sender is dropped.
17. **`BlocObserver`** logs bloc, event and state TYPES, never contents, and hands every error to `ErrorUtil.logError`; shows nothing to the user and calls no crash reporter itself. See "The observer".
18. **Test through states**: `bloc.stream`, `emitsInOrder`, `isA<...>().having(...)`; stub repository with `mocktail`; no `bloc_test`.
- Rust (section overall): Applies as-is; the `Event` enum + single loop + `State` enum is the idiomatic Rust "actor".

## What a bloc is
- Separates widgets from data with publish/subscribe: widgets add events (in) and listen to states (out); the bloc does not know who listens. Not one bloc per screen, not a view model, not a store for the whole app: ONE bloc = one domain concern of a feature (a list, a creation, a deletion). States hold the feature's own models, never DTOs or database rows. Business rules live in repositories; the bloc orders calls and turns them into states.
- Rust: Applies as-is.

## One file per bloc
- Example `products_bloc.dart`: `ProductsEvent` (`@freezed sealed`): `load()` = `_Products$LoadEvent` ("Loads the first page again."), `paginate()` = `_Products$PaginateEvent` ("Loads the next page."). `ProductsState`: four variants with `ProductsData data`; `static const ProductsState initial = ProductsState.idle(data: ProductsData.empty);` ("The state a new bloc starts from."); `bool get isProcessing => this is Products$ProcessingState;`.
- `ProductsBloc extends Bloc<ProductsEvent, ProductsState>`: ctor `({required this._repository, ProductsState? initialState}) : super(initialState ?? ProductsState.initial)` (initialState is for tests); `on<ProductsEvent>((event, emit) => switch (event) { final _Products$LoadEvent event => _products$LoadEvent(event, emit), final _Products$PaginateEvent event => _products$PaginateEvent(event, emit) })`. Handler names `_<feature>$<name>Event`.
- Handler: `try { emit(processing(data: state.data)); final page = await _repository.page(1); emit(successful(data: ProductsData.firstPage(page))); } on Object catch (error, stackTrace) { addError(error, stackTrace); emit(error(data: state.data, error: error)); } finally { emit(idle(data: state.data)); }`. Paginate: guard `if (!state.data.hasMore) return;` first; uses `state.data.nextPage` and `state.data.withPage(page)`. "Reads the first page; the old rows stay on screen until the new ones come."
- Bullets: field in every variant (`data`) is on the union (`state.data` anywhere); several values travelling together (`rows`, `nextPage`, `hasMore`) = one immutable data class (`ProductsData`) with `copyWith` or named constructors; `build.yaml` generates freezed for `lib/**/bloc/*.dart`; read states with `switch` or getters, not `when`/`map`/`maybeMap`.
- Rust: `enum ProductsEvent { Load, Paginate }`, `struct ProductsBloc { repo: Arc<dyn ProductsRepo>, state_tx: watch::Sender<ProductsState>, rx: mpsc::UnboundedReceiver<ProductsEvent> }`, `ProductsData::{EMPTY/default, first_page(page), with_page(page)}`; `initial` = `Default`. The `finally` is a trailing statement after the `Result` is handled (no early `return` in between; use a block expression). A `const` sentinel `Products$IdleState` naming is not needed in Rust; use `ProductsState::Idle{..}`. Applies as-is.

## One handler, one queue
- Overlapping calls race on state; one queue (checked `bloc` 9.2.1):
  - Each `on<E>` subscribes with its own transformer. Two `on<E>` keep own order but run simultaneously over the same state; `sequential()` on each does not change that. One `on<SealedEvent>` with a `switch` puts every event in one queue.
  - A bloc copies `Bloc.transformer` at construction (`final _eventTransformer = Bloc.transformer`): set it in the first startup step before the first bloc exists.
  - With `sequential()` the next event starts only when the previous handler's `Future` completed. A handler declared `void ... async` returns that Future under type `void`: works by accident and hides it from the analyzer. Declare `Future<void>` and await every call inside.
  - `droppable()` drops an event arriving while one runs: right for a bloc of mutations (save, delete, sign in, pay); put on the one `on<>` of that bloc. `restartable()` and `concurrent()` are NOT used: a search drops stale answers with a debounce in the widget and a query check in the handler.
  - An emit after the handler completed fails an assertion in debug ("emit was called after an event handler completed normally"): the sign of a missing `await`.
  - After `close()`, a pending handler's emits are dropped silently and `add` throws (`Cannot add new events after calling close`). Widgets stop adding before they close the bloc; a callback that can fire late checks `bloc.isClosed`.
  - A bloc drops a state `==` to current (no `onChange`, `onTransition`, rebuild). Freezed states are equal by value so emitting the same `idle(data: x)` twice is one state; mutating `x` in place and emitting it again is nothing at all.
- Rust: single `mpsc` loop = sequential; `restartable` = `JoinHandle::abort` previous + spawn (not used by the rules; a debounce + query check instead). `emit after completion` cannot happen in Rust if emit is `&self` on a sender; "send after close": `mpsc::UnboundedSender::send` returns `Err(SendError)` when the receiver is dropped, so check `is_closed()` / ignore the error rather than panic. Dedupe-equal-state: decide explicitly (`watch::Sender::send_if_modified`); the user's `control` variant notifies always, bloc variant dedupes. Mutating-in-place-then-emitting-again bug does not exist when state is owned and cloned.

## One recipe for states
- The four states are the same in every bloc so every widget and test reads them the same way. Data travels through all four; only the variant says what is happening. Adding an event adds no state. A state per step (`initial`, `sending`, `verification`, `transfer`, `transferLoading`, ...) multiplies and makes every reader check which still hold data: a wizard's step is a field of the data (`data.step`), not a state.
- `successful` is followed by `idle` in the same handler (`finally`). A listener reacting to a finished action (close dialog, refresh another list) checks `state is ...SuccessfulState`.
- An event that does no I/O and cannot fail (applying a value the widget already validated) emits `idle(data: newData)` and nothing else.
- An event without data (a deletion bloc) uses the four states without the `data` field.
- Rust: `enum Step` inside `data` for wizards (e.g. bug-report form steps if multi-step). Applies as-is.

## Where the error goes
- `DraftState` example: `try { processing; saved = await repo.save(event.draft, version: state.data.version); successful(withSaved(saved)) } on VersionConflictException { successful(withSaved(await repo.latest(event.draft.id))) } on Object catch (error, stackTrace) { addError(error, stackTrace); emit(error(...)) } finally { emit(idle(...)) }`.
- Bullets:
  - `addError` calls `onError`, which calls `Bloc.observer.onError`: every error reaches the observer ONCE, which gives it to `ErrorUtil` (keeps expected failures out of the crash reporter).
  - An error that LEAVES a handler is reported by the bloc itself (`onError`) and then rethrown into the zone where it is reported a SECOND time: never let one out. `on Object { emit(...); rethrow; }` and `Error.throwWithStackTrace` in a handler do exactly that.
  - `addError` without an `error` state leaves the screen in `processing` forever (spinner never stops, theme never loads). The recipe always emits `error` AND `idle`.
  - `error` state holds the error OBJECT, never a display string; widget turns it into text with `errorText(lcl, error)`.
  - Typed `on X catch` for a reaction of its own only (conflict the bloc resolves, fallback value); handled there, not reported. `rethrow` inside a typed `on` hands cases of that type needing no reaction to the `on Object` below.
  - An expired session (401) is not caught in every handler to reset the screen: authentication middleware's (refresh token or sign out; see dependencies "HTTP middleware"), bloc shows it as any other `error`.
  - A side read the screen can do without (counter, hint) may be caught with `on Exception catch` and reported with `ErrorUtil.logError(error, stackTrace, hint: '...')` right there, with a comment saying why the event goes on.
  - Await every `Future` inside a handler; a started-and-not-awaited `Future` escapes the `try`.
- Rust: the double-report hazard is a Dart zone artifact; in Rust a `Result` is handled exactly once by the loop. Panics inside the handler would kill the actor task: wrap each event in `catch_unwind` or spawn per event with `JoinHandle` and map `JoinError` to an `Internal` error, otherwise the controller silently stops handling events (important Rust-specific risk). `tokio::spawn` detached tasks inside a handler = unawaited Future.

### Expected and unexpected errors (bloc)
- Same split: wrong password / taken email / rejected value = feature's answer; failed parse, `StateError`, server 500 = needs attention; crash reporter for the second only.
- Data layer marks the expected kind where it reads the server's answer: throws a subtype of `ExpectedException` (`RejectedException(code: 'wrong_password')`), see repositories rule "Errors".
- The bloc does not tell them apart: every error gets `addError` and the `error` state; screen shows both through `errorText`.
- `isExpectedFailure` of the app (`lib/_core/telemetry/expected_failure.dart`) decides in one place: network and 5xx, timeout, dropped connection, 401/403, and every `ExpectedException`. (Note: here 5xx counts as expected; in `controllers.md` a server 500 is described as NOT the promised answer. The two rule files disagree on 5xx: flag for the user.) `ErrorUtil` writes both kinds to the log and queues only the unexpected one. A new expected kind is added there, not in a `catch`.
- Rust: single `AppError::is_expected()`; decide 5xx policy explicitly.

### Reporting an error (bloc)
- `ErrorUtil.logError(error, stackTrace, hint: ...)` for an exception, `ErrorUtil.logMessage(...)` for a failure that did not throw. Another reporter in the project is kept with the same split.
- Writes to log and, if unexpected, queues it for the crash reporter with the last log lines; never throws, so a `catch` may call it without a `try`.
- `print`, `debugPrint`, `developer.log` not used for errors; progress via `l` (`l.i`, `l.w`).
- Callers: the bloc observer, zone and platform handlers, startup, and a `catch` that swallows an error on purpose (a side read). A bloc handler reports through `addError`; a widget NEVER reports.
- Secrets removed before the queue; still put no token/password/key in a message.
- Rust: same as Part 1 "Reporting an error".

### Cached data first, then fresh (bloc)
- Repository has `cached()` and `fetch()`; handler: `emit(processing(state.data))`; `cached = await repo.cached(); if (cached != null) emit(processing(data: state.data.copyWith(user: cached)));` `emit(successful(data: state.data.copyWith(user: await repo.fetch())));` catch/finally as recipe. Cached rows stay while fresh load; a failed fetch keeps them.
- Rust: Applies as-is (`Option<User>` cached).

## No UI in a bloc
- The bloc layer and below (repositories, data providers, models) imports no Flutter UI.
- Text fields keep their `TextEditingController` in the widget; the widget sends values with the event (`DraftEvent.save(name: _name.text, price: _price.text)`), or validates itself first.
- Focus, scrolling, pages, animations, dialogs are the widget's. Bloc never calls `FocusManager`, `animateToPage`, a phone dialer or a toast.
- Navigation and messages come from a `BlocListener` that reads the state change.
- Theme colors and `ThemeMode` are not a bloc's state: the widget takes colors from `context.colors` (see widgets rule). A settings bloc keeps the user's choice as data (`ThemeChoice.dark`) and the app widget maps it to `ThemeMode`.
- Display text is the widget's: no `.tr()`, no Russian/English message in a state.
- Rust: NoSleep's dark horror theme: store `ThemeChoice` in settings; map to `egui::Visuals`/iced `Theme`/slint palette/CSS in the view layer only. Applies as-is.

## Immutable data
- Build the next list from the current: `[...state.data.rows, ...page.rows]`, `List.of(state.data.rows)..removeAt(index)`. A shallow `copyWith()` followed by `copy.items.add(x)` changes the list the previous state still holds.
- A model in a state is never mutated (`item.qty = ...`, `model.addToParents(...)`); build a new one with `copyWith`.
- A model's `copyWith` that must clear a nullable field takes a `ValueGetter`: `copyWith(city: () => null)`.
- A bloc keeps no data in its own fields; its private fields are what its constructor received plus subscriptions and timers.
- Rust: the shallow-copy aliasing bug is prevented by the borrow checker unless you use `Arc<Mutex<..>>`/interior mutability inside state (do not). `Option` clearing: struct-update with `field: None` is direct; no `ValueGetter` hack needed. Comment tree: immutable tree with `Arc` children and `imbl` 7.0.2 if you need cheap structural sharing on expand/collapse.

## Double taps
- The queue makes a second event WAIT; it does not drop it.
- A button whose action is running is disabled by its widget from the state (`onPressed: state.isProcessing ? null : _save`); a dialog with an async action is wrapped in `PopScope(canPop: !state.isProcessing)`.
- A bloc of mutations sets `transformer: droppable()` on its one `on<>`.
- A guard on the data (`if (state.data.saved) return;`) is the bloc's own check that the event is still needed when its turn comes.
- Rust: Applies as-is (egui `add_enabled(!processing, Button)`; iced `button.on_press_maybe(...)`; slint `enabled: !processing`).

## Blocs talk through widgets
- Blocs of one feature and different features never import each other; the owning widget connects them: `BlocListener<ProductCreationBloc, ProductCreationState>(listenWhen: (previous, current) => current is ProductCreation$SuccessfulState, listener: (context, state) => context.read<ProductsBloc>().add(const ProductsEvent.load()), child: ...)`.
- Bullets: react to a TRANSITION (`listenWhen` with previous and current state), not to a state that may be emitted again; a config widget needing another bloc's result subscribes to its `stream` in `initState`, adds an event to its own bloc, and cancels the subscription in `dispose`; data is NOT copied from one bloc into another ("load from another bloc's data"): the repository that owns it caches it and both blocs read from there; app-wide blocs (authentication, settings) are read by widgets; a feature bloc that needs the user gets it as an event argument from the widget.
- Rust: view-layer glue + shared repository cache (`Arc<RwLock<..>>` or `watch` in the repository). Applies as-is.

## Streams in a bloc
- A bloc following a stream (location, socket, DB watch) subscribes in a handler, turns each item into a PRIVATE event, and cancels in `close()`. Code: `StreamSubscription<Position>? _positions;` handler: `await _positions?.cancel(); _positions = _repository.positions().listen((position) => add(TrackerEvent.position(position)), onError: addError);` `close()`: `await _positions?.cancel(); return super.close();`.
- Bullets: the private item event goes through the same queue so an item never interleaves with a running event; `emit.forEach` keeps its handler running while the stream lives and, under `sequential()`, blocks every other event: use only in a bloc that does nothing else.
- Rust: `tokio::select!` in the actor loop over `rx.recv()` and the stream (`futures::StreamExt::next`, `tokio-stream` 0.1.19) so stream items and events share the one loop; cancel by dropping the stream/`JoinHandle::abort`. Applies as-is (and is simpler than Dart).

## Creating a bloc for a screen
- Config widget owns the screen's blocs. `ProductsConfigWidget({super.key, this.bloc})`: `bloc` = "A bloc made elsewhere (a test, a parent that shares it); this widget does not close it." State: `late final ProductsBloc _bloc;` `initState`: `_bloc = widget.bloc ?? (ProductsBloc(repository: DependenciesScope.of(context).productsRepository)..add(const ProductsEvent.load()));` `dispose`: `if (widget.bloc == null) _bloc.close();` `build`: `BlocProvider.value(value: _bloc, child: const ProductsScreen())`.
- Bullets: built synchronously, starts loading at once, the screen never waits; every bloc the widget created is closed in `dispose` right away (no `Future.delayed`); `BlocProvider(create: ...)` is NOT used for a screen's bloc (the config widget owns its life); a modal route's bloc is built where the route opens and closed when it closes: `showSearch(...).whenComplete(bloc.close).ignore();`; app-wide blocs are created in an initialization step, kept in `Dependencies`, given to the tree by `DependenciesScope` (or one `MultiBlocProvider` of `.value` above the app), closed when dependencies are disposed.
- Rust: owner-closes rule = ownership: `Option<Arc<Bloc>>` injected (not owned) vs created (owned, dropped). Applies as-is.

## Consuming a bloc in widgets
- `BlocBuilder` renders with a `switch` over the state or reads `state.data` directly when every state shows the same data.
- `BlocListener` for effects: SnackBar for `error`, closing a dialog after `successful`, navigation.
- `context.select((ProductsBloc bloc) => bloc.state.data.count)` or `BlocSelector` rebuilds only on one value; `context.watch<XBloc>()` in `build` rebuilds the whole widget on every state.
- Events added from callbacks: `context.read<ProductsBloc>().add(...)`, never in `build`.
- Rust: BlocBuilder = read latest state each frame/render; BlocListener = consume transition events; select = derived `Memo` (dioxus `use_memo`), iced view reads model. "Never add events in build" = never call `controller.load()` from the render function in immediate-mode egui (`update` runs every frame: guard with a one-shot flag or trigger from input events only). Important egui gotcha. Applies as-is.

## The observer
- `AppBlocObserver extends BlocObserver` (const): `onCreate` -> `l.v6('Bloc | ${bloc.runtimeType}.new')`; `onEvent` -> `l.d('Bloc | type | eventType')`; `onTransition` -> `l.v('${bloc.runtimeType}: ${current.runtimeType} -> ${next.runtimeType}')` (comment: TYPES only, a state may hold tokens/people's data, and the log goes into crash reports); `onError` -> `unawaited(ErrorUtil.logError(error, stackTrace, hint: '${bloc.runtimeType} failed'))`; `onClose` -> `l.v5('Bloc | type.close')`.
- Set in the first startup step with the queue: `Bloc.transformer = sequential(); Bloc.observer = const AppBlocObserver();`.
- Rust: `trait Observer { on_create, on_event, on_transition, on_error, on_close }` with default no-op methods; log with `std::any::type_name::<T>()` / enum variant names (derive a `fn kind(&self)->&'static str`, e.g. via `strum`, or hand-write), never `{:?}` of the data. `tracing` spans per controller.

## Testing a bloc
- Example: `class MockProductsRepository extends Mock implements IProductsRepository {}`; test 1: `when(() => repository.page(1)).thenAnswer((_) async => page1)`; `final bloc = ProductsBloc(repository: repository); addTearDown(bloc.close);` `final states = expectLater(bloc.stream, emitsInOrder([isA<Products$ProcessingState>(), isA<Products$SuccessfulState>().having((s) => s.data.rows, 'rows', page1.rows), isA<Products$IdleState>()])); bloc.add(const ProductsEvent.load()); await states;`. Test 2 (failed load keeps rows and returns to idle): `thenThrow(StateError('offline'))`, `initialState: ProductsState.idle(data: someRows)`, expects processing, `Products$ErrorState` (`error` isStateError, `data` == someRows), idle.
- Bullets: `bloc.stream` is broadcast and does not buffer: start the expectation, then add the event, then await; stub the repository (the bloc's interface), never the bloc; `initialState` puts the bloc where the test starts (loaded list, page in the middle); to check reporting set `Bloc.observer` to a fake recording `onError` and restore it with `addTearDown`; a widget test gives the screen a bloc through the config widget's `bloc` parameter.
- Rust: subscribe to the state channel BEFORE sending the event (a `broadcast::Receiver` created earlier, or `mpsc` recorder); `mockall` 0.15.0 or a hand fake for the repository; `new(repo, initial_state)` for the start state. Applies as-is.

## Paginated blocs
- Data class holds rows, next page and whether there is more. Bloc has `load` (first page again, rows kept on screen until new ones come) and `paginate` (next page, skipped when `!hasMore`). A failed page keeps the rows: `error` carries old data and the list shows a retry at its end. Widget triggers `paginate` near the end of the list, not while `state.isProcessing`. A list without pages keeps the same shape with `hasMore: false`.
- Rust: Applies as-is (see Part 1 pagination; cursor lives in state).

## Mistakes to avoid (seen in real bloc projects; each breaks a rule)
- A mutable model kept in a bloc field (`late final _currentState = state.model`), changed in place and emitted again: bloc drops the "new" state because it is the same object. Rust: not expressible with owned states.
- Ninety `on<E>` handlers with `droppable()` on some and `restartable()` on others: event types overlap on shared state. Rust: one match-loop.
- The whole form in the state: a dozen `TextEditingController`s, a `FocusNode`, `PageController`s, a list of page widgets, Hive writes in the model's methods. Rust: keep form buffers in the view; no I/O in model methods.
- `UnAuthenticatedException` caught in every handler to reset the screen to its first state, throwing away what the screen showed. Rust: central auth middleware/guard.
- A failed page emitting an `error` state without data: whole list disappears. Rust: `Error` variant always carries data (type system helps: make `data` non-optional).
- `if (state is ...Processing) return;` at the top of a handler: dead code under one sequential queue; a double tap still runs twice.
- `close()` with a `return` before `super.close()`, or a bloc created in `initState` and never closed. Rust: `Drop`.
- A config widget that closes a bloc passed in by its parent, or closes its own after `Future.delayed`.
- Callbacks passed down into the repository (`saveSearch(filter, event.onMessage)`). Rust: no `Box<dyn Fn>` UI callbacks in repo calls.

---

# PART 3: navigation.md

## Front matter
- name `navigation`; description: declarative navigation in one widget: the screen stack is a list of typed pages, changed by push, pop and guards; no routing package.

## Rules
1. **No routing package** (`go_router`, `auto_route`, `beamer`, ...). One `AppNavigator` widget holds the screen stack as a list of pages and builds `Navigator(pages: ...)` from it.
   - Rust: the same architecture is natural in Rust: `struct AppNavigator { stack: Vec<AppPage> }` plus a `Vec<Guard>`. See per-toolkit table below.
2. **Every screen is a typed page**: `final class XPage extends AppPage` with a stable `ValueKey`, a name and the screen as its child. Arguments are constructor parameters of the page, not a map.
   - Rust: `enum AppPage { Home, Settings, SignIn{return_to: Vec<AppPage>}, Article{id: String}, Search{..}, BugReport }` (a sealed enum with data = typed args); `fn key(&self) -> PageKey` (e.g. `String`/`(&'static str, u64)`) instead of `ValueKey`; `fn name(&self)->&'static str`. Child widget is produced by the view layer via `match page` (do NOT store widgets in the enum, which keeps the core GUI-free). Applies as-is.
3. **API**: open with `AppNavigator.push(context, const XPage())`, go back `AppNavigator.pop(context)`, replace the whole stack `AppNavigator.change(context, (pages) => [...])`, back to start `AppNavigator.reset(context)`.
   - Rust: `nav.push(page)`, `nav.pop()`, `nav.change(|pages| ...)`, `nav.reset()`. In toolkits with a message system (iced), these become `Message::Nav(NavAction)`.
4. **Redirects, titles, analytics are guards**: functions from the proposed stack to the stack to show, run on every change; each guard checks its own condition. See "Guards".
   - Rust: `type Guard = Box<dyn Fn(&Ctx, Vec<AppPage>) -> Vec<AppPage>>`; applies as-is.
5. **Signed-out user asking a protected screen** (deep link, notification) gets `SignInPage(returnTo: ...)` keeping that stack; once signed in they get it back. See "Returning after sign-in".
   - Rust: Applies as-is. For NoSleep (anonymous Reddit reading) the sign-in guard is likely unneeded; the guard machinery is still useful for deep links and titles (see gaps).
6. **Dialogs, sheets and menus are not screens**: open with `showDialog`/`showModalBottomSheet` and close with `Navigator.pop` and the context their builder gets. `showDialog` opens above every page and stays there when a guard changes the stack. See "Dialogs and sheets".
   - Rust: modal state is separate from the page stack (`Option<Modal>` on the app model; egui `Modal`/`Window`, iced `stack!`/`iced_aw` modal, dioxus conditional render, slint `PopupWindow`/`Dialog`).
7. **The stack is never empty**: a change that would empty it is ignored.
   - Rust: invariant: `assert!(!stack.is_empty())`; use a `NonEmpty` type or check in `change`.
8. **No navigator key outside the widgets**: no `NavigationService`/`DialogService` that pushes a page or shows a dialog through a global `GlobalKey<NavigatorState>` from a controller, repository or service. A controller publishes a state, and the widget's `StateConsumer` listener navigates. See "No navigator key outside the widgets".
   - Rust: do not put an `AppHandle`/`egui::Context`/`mpsc::Sender<NavCmd>` global in `core`. Navigation commands originate in the view layer reacting to state transitions. (Exception pattern: external triggers use the controlled stack, see below.)

## The navigator
- `AppNavigator` is a `StatefulWidget` around `Navigator`. Its state holds the pages; a change runs the guards and only a stack that differs from the current one is shown. "Differs" compares page OBJECTS (`identical`), not `==` (which compares keys): a page replaced by one with the same key and new data (`SignInPage(returnTo: ...)`) is shown. When the `Navigator` removes a page itself (app bar back button, swipe back), `onDidRemovePage` drops it from the stack, so the list is always what is on screen.
- Static methods find the nearest `AppNavigatorState` with `findAncestorStateOfType` (walks up the tree; fine for a tap action; never call on every build).
- `MaterialApp(home: AppNavigator(pages: const <AppPage>[HomePage()]))`.
- Rust: in Rust "identical" = `Arc::ptr_eq`/a version counter; simplest is a `generation: u64` bumped on each accepted change, or compare with full `PartialEq` on the enum INCLUDING data (so `SignIn{return_to}` differs). Note the subtlety: compare data too, not just key. "Nearest navigator" lookup = pass `&mut Nav` explicitly (egui/iced/gpui) or `use_context::<Nav>()` (dioxus). System/swipe-back removal: toolkit back event must call `nav.pop()` so the list stays truthful.

## Pages
- A page is a `MaterialPage` with key, name and screen. Example: `final class ProductPage extends AppPage { ProductPage({required int id}) : super(name: 'product', arguments: <String, Object?>{'id': id}, child: ProductScreen(id: id), key: ValueKey<String>('product-$id')); }`.
- Bullets: two pages are the same page when their keys are equal; pushing a page already on the stack MOVES it to the top instead of adding twice (Navigator refuses two pages with one key); a `change` must keep keys unique (assert); put the arguments that make the page unique into its key (`product-$id`) so two products can be on the stack at once; the sealed `AppPage` lists every screen in one file; a `switch` over it is exhaustive.
- Rust: `enum AppPage` + `fn key()`; `push` removes any page with equal key then appends; `debug_assert!` unique keys. NoSleep: `Article{id}` keyed `article-<id>`. Exhaustive `match` is native. Applies as-is.

## Guards
- A guard takes the stack a change proposes and returns the stack to show. Guards run in order on every change and again when `revalidate` (a `Listenable`, e.g. the auth controller) notifies. Code: `AppNavigator(pages: const [HomePage()], revalidate: authenticationController, guards: [...signInGuards(() => authenticationController.state.isAuthenticated)])` with comment "First: the guards after them see the stack the user gets back after sign-in. Then: a subscription guard, analytics."
- Bullets: a guard returns a NEW list, never changes the one it gets; a guard returning an EMPTY list cancels the change; guards run ONCE, in order, each on what the one before returned (not repeated until stable) so put the guards whose result others depend on first; each guard checks its own condition: a guard "never show the sign-in page" that does not first check the user is signed in empties a signed-out user's stack (`[SignInPage()]` minus the sign-in page), the change is cancelled and the protected screen stays (checked: with two guards written that way a signed-out user saw `HomePage`).
- Rust: `stack.into_iter()` fold: `guards.iter().fold(proposed, |s, g| g(ctx, s))` (pure functions `Vec<AppPage> -> Vec<AppPage>`). `revalidate` = call `nav.revalidate()` when the auth `watch` channel changes. Applies as-is.

### Returning after sign-in
- `signInGuards` is the pair of guards: Signed out: a stack of public pages only (sign-in page, sign-up pushed over) passes as is; any other stack becomes `[SignInPage(returnTo: <its protected pages>)]`. Signed in: a stack with a public page becomes the `SignInPage`'s `returnTo`, or else the protected pages left, or else `[HomePage()]`.
- Edge cases, each covered by a test:
  - `returnTo` is typed pages held in memory, not a URL string read back later: nothing to validate on the way back. A deep link is still parsed into pages first, by an allow-list (see security rule "Untrusted input").
  - `returnTo` is NOT part of `SignInPage`'s key (one sign-in page, whatever it keeps). Because the navigator compares page objects, a second deep link while the sign-in page is shown REPLACES `returnTo`: the latest request wins. (Checked: comparing with `listEquals` dropped it.)
  - When the navigator re-runs the guards (`revalidate`) while still signed out, the stack is `[SignInPage(returnTo: ...)]`, all public, and passes unchanged. A guard always returning `[SignInPage(returnTo: pages)]` would replace what it kept with an empty list.
  - The signed-in guard never returns an empty list: a sign-in page that kept nothing gives `[HomePage()]` (an empty list would cancel the change and leave a signed-in user on the sign-in page).
  - A user-chosen sign-out is followed by `AppNavigator.reset(context)` so `returnTo` holds only the first page (next person to sign in may be someone else; the server still refuses them the previous user's data). Checked: either order of the two calls ends with `returnTo == [HomePage()]`. A session that ended by itself (refresh rejected) keeps the stack: the same user signs in and continues.
  - `returnTo` lives in memory: a restart while signed out forgets it; user starts from the first page.
  - Add sign-up and password-reset pages to `isPublicPage` or the first guard sends them back to sign-in.
- Rust: `SignIn{ return_to: Vec<AppPage> }` stays in the enum; the "compare by identity" subtlety becomes "derive `PartialEq` over full data, not just key" (or generation counter). Parse deep links with an allow-list `fn parse(url:&str)->Option<Vec<AppPage>>` (never trust path segments; for NoSleep: only `reddit.com/r/nosleep/comments/<id>` shapes). Applies as-is; probably deferrable for NoSleep (no login).

## Dialogs and sheets
- Dialog, bottom sheet and menu are routes pushed with the imperative API onto a `Navigator`, into the same history as the pages: a pushed route belongs to the page below it. Which navigator depends on `useRootNavigator`:
  - `showDialog`, `showGeneralDialog`, `showCupertinoDialog`, `showCupertinoModalPopup`, `showDatePicker` default `true`: root navigator of `MaterialApp`, above `AppNavigator` and every page.
  - `showModalBottomSheet` and `showMenu` default `false`: nearest navigator, the one `AppNavigator` builds.
- Consequences (widget-test checked):
  - A dialog on the root navigator stays open over any change of the stack, including the guard that shows sign-in when the session ends. Open a dialog that shows a signed-in user's data with `useRootNavigator: false`: it then belongs to its page and goes when a guard removes that page.
  - A route on `AppNavigator`'s navigator stays with its page: a page pushed over it covers it; going back shows it again; removing the page removes it.
  - Close a dialog with the context its `builder` gets: `Navigator.pop(context)` with the page's context, under a root-navigator dialog, pops the page and leaves the dialog open.
  - On either navigator the dialog is a sibling of its page, not a child: it does not see the scopes inside the page (a feature's config widget). Pass it what it needs (see dependencies rule "Global: `Dependencies` and `DependenciesScope`").
- Rust: Flutter-only mechanics (root vs nearest navigator, context choice). The principle to keep: decide whether a modal is page-scoped (cleared when its page goes) or app-scoped (survives stack changes); model it as `modal: Option<Modal>` per page vs on the app; and pass data into modals explicitly (no ambient scope).

## Tabs
- A tab with its own history is a second `AppNavigator` inside the tab; tabs stay alive in an `IndexedStack`.
  - Static methods find the NEAREST navigator: `AppNavigator.push(context, page)` inside a tab changes that tab's stack. To change the OUTER stack (full-screen page over tabs), pass a context above the tab's navigator: the tabs screen's own, or `AppNavigator.maybeOf(context)?.context` (the inner navigator's place in the tree, which finds the outer one).
  - System back pops the tab on screen only. `AppNavigator` reads `Visibility.of(context)` (false in a child an `IndexedStack` does not show) and disables its back handling there. Checked: without that, one back press popped hidden tabs too, and a hidden tab with pages kept the back press when the visible tab was at its first page.
- Rust: `struct TabNav { tabs: Vec<Nav>, active: usize }` plus an outer `Nav`; back handler routes to `tabs[active]` first then outer. NoSleep: four feed sort modes are probably a segmented control, not tabs; tablets/desktop may want a two-pane master/detail instead (feed list + article), which is a layout choice over the same stack (show top two pages side by side). Applies as-is (concept).

## Controlled stack
- `AppNavigator.controlled(controller: ValueNotifier<List<AppPage>>)` lets code outside the widget tree read and set the stack (deep link, notification tap, test). The navigator listens to the controller and writes every change back, so both always agree. (Implementation detail in Examples: `_writeController` removes its own listener while writing to avoid hearing itself.)
- Rust: expose the stack as `watch::Sender<Vec<AppPage>>`/`Arc<RwLock<..>>` or a command channel `mpsc::Sender<NavCmd>` consumed by the UI loop (egui: `ctx.request_repaint()` after sending; iced: `Subscription`/`Task`; tauri: emit event / `deep-link` plugin; dioxus: `use_coroutine`). Echo-avoidance: apply external change, then publish the guarded result back (do not re-enter). Applies as-is, toolkit-specific plumbing.

## No navigator key outside the widgets
- A global `GlobalKey<NavigatorState>` read from controller/repository/service (`navigatorKey.currentState!.push(...)`, `showDialog(context: navigatorKey.currentContext!)`, Stacked's `NavigationService`/`DialogService`) lets any code open UI at any time: dialogs from code the user did not touch, and nothing using it is testable without the whole app. Nothing below the widgets holds a `BuildContext` (controllers rule), and a navigator key is a `BuildContext` reached through a global.
- A controller publishes a state; the `listener` of the screen's `StateConsumer` pushes the page or shows the dialog. Code outside the tree that must change the stack (deep link, notification tap) sets it via `AppNavigator.controlled`.
- Rust: no global `static NAV: OnceLock<..>`; core crate has no UI handle. Platform events (deep links, notification taps) enter through the one controlled-stack channel. Applies as-is.

## System back
- On Android the system back button reaches the root navigator of `MaterialApp`, not the one `AppNavigator` builds. `AppNavigatorState.build` wraps its `Navigator` in a `NavigatorPopHandler` that pops the inner navigator. No `GlobalKey` needed: a `NavigatorObserver` passed to `observers` exposes the `NavigatorState` as `observer.navigator` (`null` before first build). Same works for any imperative `Navigator`.
- `MaterialApp.builder`'s `child` is the app's root navigator, and an app may return its own navigator there. Do NOT do that with `AppNavigator`: with no `home` or `routes`, `MaterialApp` builds no navigator, system back finds nothing to pop, and on Android the app closes on the first back press. Keep `AppNavigator` as `home`; use `builder` for what wraps every screen (text scaling, a banner), returning `child`.
- The sign-in screen is a page too, chosen by a guard when signed out. Showing it from `builder` in place of the navigator (`user is Unauthenticated ? LoginScreen() : child`) puts it above the `Navigator` and so above its `Overlay`: checked, a `Tooltip` there throws "No Overlay widget found", `showDialog` finds no `Navigator`, and a text field's selection menu needs the same `Overlay`.
- Rust: Flutter-only for `Navigator`/`Overlay` mechanics. The behavior to keep: wire the platform back (Android back button / gesture, browser back in web, Esc/Alt+Left on desktop) to `nav.pop()`, and when the stack is at its root let the OS exit. Per toolkit: egui+eframe on Android via `android-activity` back key event; Tauri 2 mobile `back button` event plugin and `history` in the webview; dioxus web uses the browser History through `dioxus-router`; slint Android backend handles back as key event `Key.Escape`-like (verify); iced Android is experimental (see gaps).

## Examples (navigation)

### `app_pages.dart`
- `sealed class AppPage extends MaterialPage<void>`: const ctor requires `name`, `arguments`, `child`, `key` (`LocalKey`); `name` getter falls back to `'unknown'`; `arguments` getter returns the map when non-empty else `const {}`; `operator ==` is `other is AppPage && other.key == key`; `hashCode => key.hashCode`. Pages: `HomePage` (name `'home'`, key `ValueKey('home')`), `SettingsPage` (`'settings'`), `SignInPage({this.returnTo = const []})` (name `'sign-in'`, key `ValueKey('sign-in')`; `returnTo` NOT in the key: "a guard can replace the page without adding a second one"; "The stack the user asked for while signed out, shown once they are signed in").
- Rust: `enum AppPage` + `impl PartialEq` by key (as the rules) BUT compare identity/generation separately for "changed" detection. Applies as-is.

### `app_navigator.dart`
- Types: `typedef AppNavigationState = List<AppPage>;` `typedef AppNavigatorGuard = AppNavigationState Function(BuildContext context, AppNavigationState state);`.
- `AppNavigator` ctor params: `pages` (assert non-empty), `guards`, `observers`, `transitionDelegate` (default `DefaultTransitionDelegate`), `revalidate` (`Listenable?`), `key`; named ctor `AppNavigator.controlled({required ValueNotifier<AppNavigationState> controller, ...})` asserts `controller.value.isNotEmpty`, `pages = controller.value`.
- Statics: `maybeOf(context)` = `findAncestorStateOfType<AppNavigatorState>()`; `change(context, fn)` = `maybeOf(context)?.change(fn)`; `push(context, page)` = change that removes any `other != page` equal-key entry and appends `page` (moves existing to top); `pop` = remove last (no-op if empty); `reset` = `navigator.change((_) => navigator.widget.pages)`.
- `AppNavigatorState`: `_observer = NavigatorObserver()` exposing `navigator`; `_state`; `state` getter; `initState` sets `_state = widget.pages`, builds `_observers` (own + user), adds `revalidate` listener and controller listener, calls `_onController()`; `didChangeDependencies` calls `revalidate()` (guards may depend on inherited widgets); `didUpdateWidget` rewires listeners when `revalidate`/`observers`/`controller` identity changes; `dispose` removes listeners; `change(fn)` = `_show(fn(_state.toList()))` (a COPY, so guards/fn cannot mutate the live list); `revalidate()` = `_show(_state)`; `_onController` ignores when `identical(controller.value, _state)`.
- `_show(proposed)`: `if (!mounted || proposed.isEmpty) return;` then `guards.fold(proposed, (pages, guard) => guard(context, pages))`; `assert` unique keys; `if (next.isEmpty || _isSameStack(next, _state)) { _writeController(); return; }` else `_state = UnmodifiableListView(next); _writeController(); setState(() {});`.
- `_isSameStack`: same length and `identical` element-wise (NOT `==`). `_writeController`: keeps the controller equal to the stack on screen, removing/re-adding its own listener around the write. `_onDidRemovePage(page)` = `change((pages) => pages..removeWhere((p) => p.key == page.key))`.
- `build`: `visible = Visibility.of(context)`; `NotificationListener<NavigationNotification>(onNotification: (_) => !visible, child: NavigatorPopHandler(enabled: visible, onPopWithResult: (_) { if (visible) navigator?.maybePop(); }, child: Navigator(pages: _state, transitionDelegate:, onDidRemovePage: _onDidRemovePage, observers: _observers)))`. Comment: `visible` false in a tab an `IndexedStack` does not show: that stack neither takes system back nor tells navigators above whether it can pop.
- Rust: this is ~60 lines as a plain struct: `struct Nav { stack: Vec<AppPage>, initial: Vec<AppPage>, guards: Vec<Guard>, version: u64 }` with `fn change(&mut self, f: impl FnOnce(Vec<AppPage>)->Vec<AppPage>)`, `fn show(&mut self, proposed)` (reject empty, fold guards, assert unique keys, ignore if same, else assign and `version += 1`), `fn revalidate(&mut self)`. Pure and unit-testable without a GUI. Applies as-is.

### `sign_in_guards.dart`
- `bool isPublicPage(AppPage page) => page is SignInPage;` ("add sign-up and password reset here"). `signInGuards(bool Function() isSignedIn)` returns two guards. Guard 1 (signed out): `if (isSignedIn() || pages.every(isPublicPage)) return pages;` else `[SignInPage(returnTo: List.unmodifiable([for page in pages if !isPublicPage(page)]))]`. Guard 2 (signed in): `if (!isSignedIn() || !pages.any(isPublicPage)) return pages;` find first `SignInPage` with non-empty `returnTo` and return it; else `rest = non-public pages`; `rest.isEmpty ? [HomePage()] : rest`.
- Rust: two closures capturing `Arc<dyn Fn()->bool>`/the auth `watch::Receiver`. Applies as-is. Directly testable with plain unit tests.

### `app.dart`
- `App extends StatelessWidget`: `MaterialApp(home: AppNavigator(pages: const <AppPage>[HomePage()]))`; comment: "AppNavigator as the home (it handles the Android back button itself)".
- Rust: app root builds `Nav::new(vec![AppPage::Home])` and hands it to the shell.

---

# Rust UI-stack equivalents

Verified crate versions from crates.io (2026-12-11). "Hand-rolled" means write the stack/guards yourself (the `Nav` struct above works in every toolkit because it lives in the GUI-free core).

## State management by toolkit (controller state out, calls in, transitions for listeners)
| Toolkit | Verified version | Where state lives / how a view subscribes | Sequential queue / async | Transition ("listener") hook |
|---|---|---|---|---|
| egui/eframe | 0.38.0 (2026-12-01) | Immediate mode: `App::update` runs every frame; read `controller.state()` (a `watch::Receiver::borrow()` or `Arc<Mutex<State>>`) each frame. | tokio runtime in a background thread; controllers `tokio::spawn`; on state change call `ctx.request_repaint()` (clone `egui::Context` into the notifier only in the VIEW crate, never in core). `egui_inbox` 0.14.0 (2026-10-19, small, 155k downloads) offers a UI-safe inbox that wakes repaint. | Keep `prev_state` per screen and compare, or drain an event channel each frame. Never call `controller.load()` unguarded in `update` (runs per frame). |
| iced (Elm) | 0.14.0 (2025-12-07; just over 12 months, flag) | `Model` + `Message` + `update` + `view`. Each controller = sub-model + sub-`Message`; calls out = `Task::perform(async {..}, Message::Loaded)`; subscriptions via `Subscription` (stream of state transitions). | `update` is already sequential per message, but async tasks overlap: still need the per-controller Mutex/queue for Sequential/Droppable semantics. | Natural: `Message::Feed(FeedEvent::StateChanged{old,new})` handled in `update`; best fit to "react to a transition". Matches the bloc.md shape (events in, states out) almost 1:1. |
| slint | 1.19.1 (2026-11-24) | `.slint` properties + models (`VecModel`); Rust sets properties from state via `slint::invoke_from_event_loop`/`Weak<Window>::upgrade_in_event_loop`. | tokio on another thread, marshal back with `upgrade_in_event_loop`. | Callbacks in `.slint` call Rust; `changed` handlers on properties; transitions computed in Rust glue. State enum has to be flattened to properties/structs/enums for the `.slint` side. |
| dioxus | 0.7.10 (2026-11-27); dioxus-signals 0.7.10 | `use_signal`/`use_store`/`GlobalSignal`/context; `use_resource`, `use_coroutine` for async. | `use_coroutine` (a channel-fed loop) = built-in sequential queue = the bloc `on<Sealed>` shape; spawn tasks with `spawn`. | `use_effect` with previous value, or `use_memo`. Signals are implicit tracking (MobX-like): fine as a holder of published state. |
| gpui | 0.3.0 (2026-12-09; new, API unstable, GPUI is Zed's framework, very low download count 715k) | `Entity<T>` models with `cx.notify()`, `cx.observe`, `cx.subscribe` (typed events = pub/sub), `cx.spawn` for async. | executor via `cx.spawn`/`background_executor`; add own queue for Sequential/Droppable. | `cx.subscribe(&entity, |this, _, event, cx| ..)` gives typed transition events: the closest to `StateConsumer.listener` of all candidates. |
| Tauri | 2.13.0 (2026-11-28) | Rust core = controllers; frontend (web stack) subscribes via `app.emit` events / `Channel`; state in `tauri::State`/managed state; commands = calls in. | tokio is built in (`tauri::async_runtime`). Per-controller Mutex gives Sequential/Droppable. | Emit a transition event per `set_state` (`emit("feed://state", payload)`); `ts-rs` 12.0.1 / `specta` 1.0.5 + `tauri-specta` 1.0.2 (verified, current) generate TS types from the Rust state enums. Navigation lives in the web frontend. |
| flutter_rust_bridge | 2.13.0 (2026-09-12; verified) | If the UI stays Flutter, the Rust core exposes `Stream<State>` via `StreamSink` and async fns; Dart keeps widgets, config widgets and navigator rules. | Rust side handles queue (Mutex); Dart controllers become thin adapters. | Dart `StateConsumer` listens to the bridged stream; same rules. Rust enums with data map to Dart sealed classes (freezed-like). Simplest migration path for the state/controller rules, since Part 1 and Part 3 stay Dart. |

## Navigation/stack concept by toolkit
| Toolkit | Built-in navigation/stack? | Recommendation |
|---|---|---|
| egui/eframe | No built-in. `egui_router` 0.10.0 (2026-10-19, 42k downloads, active) provides route/history/transitions; `egui_nav` 0.2.0 last updated 2024-12-08 (over 12 months, stale, flag, avoid). | Hand-roll `Nav` (best; matches `AppNavigator` + guards exactly) or evaluate `egui_router` for transitions only. |
| iced | No built-in router (iced 0.14.0). | Hand-roll: `Vec<AppPage>` in the model, `view` matches the top page; guards in `update`. Elm-style makes the guard fold trivial. |
| slint | No Rust-visible router. Hand-roll with an `enum`/`int` property or conditional elements and a Rust-side stack (Slint has no built-in page stack; verify against current docs when deciding). | Hand-roll Rust `Nav`; push result into a `current-page` property; platform back through key events. |
| dioxus | YES: `dioxus-router` 0.7.10 (updated 2026-11-27, 2.5M downloads): `#[derive(Routable)]` enum = typed pages (maps exactly onto `sealed AppPage`), nested layouts (tabs), URL sync on web, `use_navigator()`. Guards: via `#[route(..)]` redirects / `use_effect` + `navigator.replace`, or hand-rolled `Nav` signal for the exact "proposed stack to shown stack" guard semantic (router is history-based, not a declarative stack). | Router gives typed enum routes and web back; wrap with own guard fn for the sign-in/returnTo semantics. |
| gpui | None built-in (gpui 0.3.0). | Hand-roll `Nav` as an `Entity`; views per page. |
| Tauri | The web frontend decides: any JS router (React Router, etc.), or a Rust-side stack emitted as events. Mobile back: Tauri 2 mobile back-button event. | If using a web frontend, navigation is outside Rust; keep guards/typed pages in Rust core only if you want the same invariants. |
| flutter_rust_bridge | Dart side: keep the existing `AppNavigator` rules unchanged. | Nothing to port. |

## Cross-cutting Rust idioms (the recipe, once)
- 4-state recipe: `enum State { Idle{data}, Processing{data}, Successful{data}, Error{data, error: Arc<AppError>} }` + `fn data()`. `thiserror` 2.0.21 for `AppError`.
- Sequential handler: `tokio::sync::Mutex<()>` held across the body (fair FIFO) or single `mpsc` loop. Droppable: `try_lock()` returns None.
- `handle(body, on_error, on_done)`: run body (`catch_unwind` via `futures` 0.3.34 `FutureExt::catch_unwind` or `tokio::spawn` + `JoinError`), observer first, then on_error, then on_done always; return `Option<T>`.
- Cancel on dispose: `tokio_util::sync::CancellationToken` + `drop_guard()` (tokio-util 0.7.20) or `JoinHandle::abort` in `Drop`. Debounce: abort-and-respawn a `tokio::time::sleep` task.
- Transitions for listeners: `tokio::sync::broadcast` (every transition) alongside `watch` (latest), because `watch` coalesces.
- Observer: single `trait ControllerObserver` installed once; implemented with `tracing` 0.1.44 + `tracing-subscriber` 0.3.23; optional `sentry` 0.49.6 for unexpected only; ring buffer of last 100 lines; secrets scrubbed.
- Tests: `#[tokio::test]` + `tokio::time::pause`; fakes for repo traits (or `mockall` 0.15.0); assert transition sequences.
- Persistence (settings, cache): repository over `rusqlite` 0.44.0 (updated 2026-12-10) or files; never serialize states.
- Collections: `imbl` 7.0.2 or `Arc<Vec<T>>`; `indexmap` 2.14.2 for id-merge dedupe.

## Crate verification table (curl crates.io API, 2026-12-11; none yanked at max_stable_version where checked; "checked yanked" = version endpoint)
| Crate | max_stable_version | updated_at | downloads | Flag |
|---|---|---|---|---|
| tokio | 1.54.1 | 2026-10-21 | 1.33B | ok, version not yanked |
| tokio-util | 0.7.20 | 2026-10-09 | 1.06B | ok, not yanked |
| tokio-stream | 0.1.19 | 2026-07-22 | 653M | ok (about 5 months) |
| futures | 0.3.34 | 2026-11-02 | 1.03B | ok |
| thiserror | 2.0.21 | 2026-09-23 | 2.09B | ok |
| anyhow | 1.0.105 | 2026-11-23 | 1.30B | ok |
| tracing | 0.1.44 | 2025-12-18 | 1.18B | near 12 months (about 11.8); ok but watch |
| tracing-subscriber | 0.3.23 | 2026-03-13 | 834M | ok |
| async-trait | 0.1.92 | 2026-08-08 | 911M | ok (only needed for `dyn` async traits) |
| async-channel | 2.5.0 | 2025-07-06 | 435M | over 12 months old; stable/complete crate, not recommended (use tokio channels) |
| egui | 0.38.0 | 2026-12-01 | 36M | ok |
| eframe | 0.38.0 | 2026-12-01 | 28.6M | ok |
| egui_router | 0.10.0 | 2026-10-19 | 42k | ok, not yanked; small/niche |
| egui_nav | 0.2.0 | 2024-12-08 | 1.4k | STALE (>12 months), niche: avoid |
| egui-modal | 0.6.0 | 2024-12-21 | 113k | borderline/stale (~11.7 months); newer egui has built-in `Modal`: avoid |
| egui_inbox | 0.14.0 | 2026-10-19 | 155k | ok, niche |
| egui_tracing | 0.5.0 | 2026-11-24 | 27k | ok, optional (in-app log viewer) |
| iced | 0.14.0 | 2025-12-07 | 3.78M | just over 12 months; not yanked; check master/next release |
| iced_aw | 0.14.1 | 2026-04-27 | 649k | ok (widgets/modals for iced) |
| slint | 1.19.1 | 2026-11-24 | 3.19M | ok |
| dioxus | 0.7.10 | 2026-11-27 | 4.32M | ok |
| dioxus-router | 0.7.10 | 2026-11-27 | 2.54M | ok |
| dioxus-signals | 0.7.10 | 2026-11-27 | 4.66M | ok |
| gpui | 0.3.0 | 2026-12-09 | 716k | ok but young and unstable API (pre-1.0) |
| tauri | 2.13.0 | 2026-11-28 | 53.4M | ok |
| flutter_rust_bridge | 2.13.0 | 2026-09-12 | 9.4M | ok, not yanked |
| leptos | 0.8.23 | 2026-12-04 | 7.0M | ok (not a candidate in the brief; mentioned only as signals family) |
| crux_core | 0.20.0 | 2026-08-07 | 407k | ok (Elm/Redux-style cross-platform core; optional, contradicts "many small controllers") |
| imbl | 7.0.2 | 2026-09-09 | 19.1M | ok (use this) |
| im | 15.1.0 | 2022-04-29 | 37.5M | UNMAINTAINED (>4 years): avoid |
| rpds | 1.2.1 | 2026-05-15 | 25.6M | ok alternative |
| indexmap | 2.14.2 | 2026-09-05 | 2.10B | ok |
| reqwest | 0.13.5 | 2026-09-08 | 1.03B | ok (HTTP; not part of these rules but referenced by error mapping) |
| rusqlite | 0.44.0 | 2026-12-10 | 186M | ok |
| sentry | 0.49.6 | 2026-11-16 | 74M | ok (optional crash reporter) |
| tokio-retry | 0.3.2 | 2026-06-09 | 110M | ok (only for idempotent calls) |
| tokio-test | 0.4.6 | 2026-09-25 | 118M | ok |
| mockall | 0.15.0 | 2026-06-28 | 206M | ok |
| futures-test | 0.3.34 | 2026-11-02 | 15M | ok |
| rstest | 0.29.1 | 2026-11-29 | 166M | ok |
| insta | 1.49.0 | 2026-10-03 | 147M | ok |
| pretty_assertions | 1.4.1 | 2024-09-15 | 256M | >12 months since release; still common, optional |
| smol | 2.0.2 | 2024-09-07 | 32M | >12 months; not recommended here (tokio chosen) |
| ts-rs | 12.0.1 | 2026-01-31 | 28M | ok (about 10 months) |
| specta | 1.0.5 | 2026-12-08 | 8.3M | ok |
| tauri-specta | 1.0.2 | 2026-12-09 | 2.4M | ok |
Yanked check: the `version` endpoint was queried for tokio 1.54.1, tokio-util 0.7.20, egui_router 0.10.0, iced 0.14.0, gpui 0.3.0, flutter_rust_bridge 2.13.0: all `yanked=False`. `max_stable_version` from the crates API excludes yanked releases for the other crates.
No `tokio` crate download or `bloc`-like Rust crate was recommended from memory; none exists in these rules (the design is hand-rolled by intent).

---

## Open questions / gaps

1. **Transition delivery vs `watch`.** The rules require observing transitions (`oldState`, `newState`) and a short-lived `error` state. `tokio::sync::watch` coalesces and may skip `error`. Need `broadcast`/`mpsc` for transitions in addition to a latest-value channel. Which one depends on toolkit (egui polls per frame; iced/gpui/dioxus are event-driven).
2. **Queue implementation choice** (Mutex-held-across-await vs single `mpsc` actor loop). The rules show both shapes (`control` handler vs `bloc` single `on<>`); undecided which Rust form to standardize. Droppable semantics on an actor loop need a `try_send` or busy flag.
3. **Panic isolation.** Dart's guarded zone has no direct Rust analog; a panic in a handler can kill the actor task or poison a lock. Needs a policy (`catch_unwind`, per-event spawn, or `panic = "abort"`) and WASM/Android considerations (panic=abort on some targets).
4. **"Dispose" semantics** (errors after dispose go nowhere, `done` still runs) are specified for Dart `control`; the Rust `Drop`/`CancellationToken` version needs an explicit decision, especially for toolkits where the view owns the controller (egui `App` struct) versus ones with component lifecycles (dioxus).
5. **Cursor pagination.** The rules use page-number plus "full page means more". Reddit listings use `after` fullname cursors and `limit`; the state recipe still applies, but `LocalPaginationUtil` needs replacing. "More" children in the comment tree (`morechildren`) are not covered by any of these three files.
6. **Navigation depends on toolkit**: built-in for dioxus (`dioxus-router`); everything else is hand-rolled (the GUI-free `Nav` core struct works anywhere). Tauri with a web frontend moves navigation out of Rust entirely; flutter_rust_bridge keeps the Dart navigator rules untouched. Tablet/desktop master-detail layout over the same stack is a view choice not covered by these files.
7. **Android/web back handling and deep links** differ per toolkit (system back wiring, browser history on web, `deep-link` for Tauri). The "System back" section is Flutter-specific; the behavior must be reimplemented per target. Android support of iced and gpui is not verified here (not researched); egui, slint, dioxus, tauri have Android paths but maturity was not verified in this pass.
8. **Guards for NoSleep**: the sign-in/return-to machinery is only relevant if the app gets accounts. For a read-only reader the guard mechanism is optional; title/analytics guards are the only likely use.
9. **Rule conflict to resolve**: `controllers.md` treats a server 500 as an unexpected error (crash-reporter queue); `bloc.md` lists "the network and 5xx" as expected. Pick one policy for the Rust `AppError::is_expected()`.
10. **Freezed `==`/dedupe policy** differs: `bloc` drops equal consecutive states; `control` does not. Decide for the Rust state channel (rules favor `control`: notify on every `set_state`).
11. **Referenced rules not in this digest** (other files, other agents): `docs/rules/localization.md` (`errorText`), `repositories.md` ("Errors"), `dependencies.md` (`Dependencies`/`DependenciesScope`, HTTP middleware), `architecture.md` ("Single source of truth", "What the repository does", "Where the pieces live"), `security.md` ("Crash reports", "Untrusted input"), `testing.md` (mocktail, `fakeAsync`), `widgets.md` ("Listeners and dispose"). Their Rust mapping (DI, repository stream) affects how controllers get constructed.
12. **Immediate-mode (egui) vs retained-mode**: "never add events in `build`" and "never call `findAncestorStateOfType` on every build" translate to "never trigger loads or search in `update`/`view` without a one-shot guard"; only matters if egui is chosen.
13. **Persistent collections vs `Arc`**: whether `imbl` is needed (comment tree expand/collapse) or `Arc<Vec<T>>` suffices depends on profiling, not decidable from the rules.
14. **Observer injection for tests**: the rules rely on a mutable global `Controller.observer` swapped in tests; in Rust a global `OnceLock` cannot be reset, so injecting the observer per controller (default to the global) is a proposed adaptation, not from the rules.
15. **gpui 0.3.0** is a very young crate (715k downloads, pre-1.0); `cx.subscribe`/`Entity` semantics were mapped from general knowledge of the crate's design and not verified in docs in this pass.
