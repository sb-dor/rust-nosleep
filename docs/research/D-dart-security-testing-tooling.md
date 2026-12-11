# Digest: dart.md, security.md, testing.md, tooling.md (Flutter rules -> Rust port)

Source: `fagent-src/assets/knowledge/rules/{dart,security,testing,tooling}.md` (read completely).
Treated as data. "Rust:" lines give the port mapping. Crate facts were checked on crates.io on 2026-12-11
(version = max_stable_version; "stale" = not updated in over 12 months). Crate table at the end.

Notation: `$` names, "checked" means the source author verified the behavior empirically.

---------------------------------------------------------------------------------------------------
# PART 1: dart.md
---------------------------------------------------------------------------------------------------

## Rules (summary list at top of dart.md)

1. Patterns (Dart 3): `switch` over sealed type, `if (x case ...)` for one shape, destructuring in `final`/`var`/`for`. No `is` chains plus casts.
   Rust: Applies as-is. `match`, `if let`, `let ... else`, destructuring `let (a, b) = ...;`, `for (k, v) in map`. No downcasting chains; use enums.
2. `switch` over `sealed` class/enum lists every case, no `_` arm, so the compiler flags a variant a change forgot.
   Rust: Applies as-is and is the default: `match` is exhaustive. Avoid `_ =>` on your own enums; add `#[non_exhaustive]` only on public library enums.
3. Throw `Exception` for failures the caller cannot check ahead (network, file, server answer, input); `Error` only for a bug. Throw a named type, never `Exception('text')`, a `String` or a map; never catch an `Error` subtype to recover. (See Errors and exceptions.)
   Rust: Expected failure = `Result<T, E>` with a `thiserror` enum (library/data layer). Bug = `panic!`/`unreachable!`/`debug_assert!` (never `catch_unwind` to recover). `anyhow` only at the app top level.
4. Independent futures run at once with `.wait` on a record (`await (a(), b()).wait`), keeping types and all errors; not `Future.wait`; never start futures then await one by one.
   Rust: `tokio::try_join!(a(), b())` (fails fast, typed tuple) or `tokio::join!` (all results). Futures in Rust are lazy, so the "started then awaited later" trap does not exist; use `tokio::spawn`/`JoinSet` only for real parallel tasks. `futures::join!` if runtime-agnostic.
5. Class modifier by role: `abstract interface class` = contract (repository, data provider), `final class` = implementation/state/exception nothing extends, `sealed class` = closed family, `base` only when every subtype inherits code.
   Rust: trait = contract, plain `struct` (types are final by default, no inheritance) = implementation, `enum` = closed family. `base` has no equivalent; use composition or a trait with default methods.
6. A method a subclass in another file implements is public, `@protected` and `@visibleForOverriding`, never private (a private member cannot be implemented from another library).
   Rust: Flutter-only, no Rust equivalent (no inheritance). Template-method pattern becomes a trait with required method plus provided default method calling it; privacy is not a problem because trait methods are public by trait visibility.
7. Parse JSON with map patterns (`if (json case {'id': final int id})`), not `json['id'] as int`; write by hand, no `json_serializable`/freezed `fromJson`.
   Rust: `serde` (`#[derive(Deserialize)]`) plus `serde_json`. Rust has no cast-error problem; a mismatch is a `serde_json::Error`. Use `Option<T>` / `#[serde(default)]` for optional fields. The "no code generator" reasoning does not apply (derive macros need no build step). The hand-written rule's intent (clear error on shape mismatch) is met by `serde_json::Error` with path (consider `serde_path_to_error`, not verified).
8. `Object` = any non-null; `Object?` = anything; `dynamic` is absence of type checks. Use `Object?` (JSON is `Map<String, Object?>`) and narrow with patterns; `dynamic` only for rare JS interop.
   Rust: Applies as-is by construction (no `dynamic`). Untyped JSON is `serde_json::Value`; narrow with `match`/`as_str()`, or better deserialize straight into structs.
9. No `!` after a null check of a field or getter: bind with pattern or local `final`.
   Rust: Applies as-is. Avoid `.unwrap()`; use `if let Some(x) = ...`, `let Some(x) = ... else { return ... }`, `?`. `.unwrap()` only for invariants the code itself keeps (use `.expect("why")`).
10. A record is for a few values returned together from one function; anything with behaviour, per-field docs, or longer life is a `final class`.
    Rust: tuples for 2-3 transient values; named `struct` otherwise (type alias for a tuple used in many signatures).
11. Iterate with `for (final x in xs)`, not `forEach` with a literal; copy a list with `List.of`/`[...xs]`, not `List.from`; never change a collection the code did not create (`const []` default throws on `add`).
    Rust: Applies as-is for iteration (`for x in &xs`, iterator adapters). Copying: `.clone()` / `.to_vec()`. The const-mutation trap does not exist (ownership and `mut` are compile-checked).
12. Count/limit/cut user-visible text with `characters` (grapheme clusters), not `length`/`substring` (UTF-16 units).
    Rust: `unicode-segmentation` (`UnicodeSegmentation::graphemes(true)`). `str::len()` is UTF-8 bytes, `chars()` is scalar values; neither is graphemes. Slicing at a non-char boundary panics, so use `char_indices`/graphemes for truncation.
13. A function that never returns normally returns `Never`, not `void`.
    Rust: Applies as-is: return type `!` (stable only for `fn() -> !` in signatures; for helpers returning a generic use `-> !` or `Result<Infallible, E>`). `panic!`, `std::process::exit`, infinite loops are `!`.
14. In UI code check the platform with `defaultTargetPlatform`/`Theme.of(context).platform` and web with `kIsWeb`; code needing `dart:io` or JS is split by conditional import; `Platform` unavailable on web; web detection tricks break (`identical(0, 0.0)` true in dart2js, false in dart2wasm; `dart.library.js_util` undefined under Wasm; `kIsWeb` reads `dart.library.js_interop`).
    Rust: `#[cfg(target_arch = "wasm32")]`, `#[cfg(target_os = "android")]`, `cfg!(...)`, `cfg_attr`; split into modules per target (`#[cfg_attr(..., path = "x_web.rs")]`) behind one trait. Compile-time, so no run-time detection tricks. Depends on GUI toolkit for "UI decides by platform" (see Open questions).
15. Public APIs get `///` doc comments: first sentence short summary ending with period, blank line, then detail; say what the code cannot (why/when/what caller must know); do not repeat name/signature; document a getter or its setter, not both; refer to `[name]`.
    Rust: Applies as-is with `///` rustdoc. First line summary, blank line, details; refer with intra-doc links ``[`name`]``; `#![warn(missing_docs)]` for public crates; `# Errors`, `# Panics`, `# Examples` sections. Doctests are free tests.
16. Return `Future<void>`, not `FutureOr<void>`; a callback parameter may be `FutureOr<void> Function()` to accept sync and async.
    Rust: Flutter-only, no Rust equivalent (no FutureOr). Pick sync `Fn` or async (`Fn() -> impl Future` / `BoxFuture`); `async fn` in traits is stable.
17. An error not awaited inside a `try` goes to the zone, not the `catch`; root handlers report it (`PlatformDispatcher.instance.onError`); do not wrap code in zones. (See Zones.)
    Rust: Spawned task errors are held in the `JoinHandle`; an un-awaited `tokio::spawn` that panics is only logged by the runtime, and a `Result::Err` is silently dropped. Always keep and `.await` handles (or `JoinSet`), and install `std::panic::set_hook` plus `tracing` for unhandled panics. `#[must_use]` on futures and results helps.
18. A `Future` kept in a field (`late final`, `??=`) keeps its failure; clear on failure for retry (`LazyFuture`); never start a `Future` in a constructor that nobody awaits. (See Cached futures.)
    Rust: Futures are lazy and not cacheable by default. For once-initialised async state use `tokio::sync::OnceCell::get_or_try_init` (a failure is NOT stored, so retry works, which is exactly the LazyFuture behavior). Sync: `std::sync::OnceLock`/`LazyLock`. Constructors are plain `fn new` (sync); async work goes into `async fn open()`/`load()`.
19. Debug-only code in `assert(() {...; return true;}())` or `if (kDebugMode)`. (See Debug-only code.)
    Rust: `debug_assert!`, `#[cfg(debug_assertions)]`, `if cfg!(debug_assertions) { ... }`.
20. A comparator returns `a.compareTo(b)`, never `a - b`; `List.sort` is not stable, break ties on a second key.
    Rust: `a.cmp(&b)` / `partial_cmp` / `f64::total_cmp`, `sort_by_key`. Rust's `sort`/`sort_by` ARE stable; `sort_unstable*` are not. Chain with `.then_with(|| a.id.cmp(&b.id))` or `Ordering::then`. Integer subtraction overflows (panics in debug), so the "never subtract" rule still holds.

## Zones

Facts (all documented, no rule beyond them):
- Every async code runs in a zone; `main` in `Zone.root`; `runZoned`/`runZonedGuarded` make a child. Callbacks (`then`, `listen`, `Timer`, microtask) run in the zone where they were registered; a stream's `onData` runs in the zone that called `listen`.
- `try`/`catch` catches async errors only when the code is `await`ed inside the `try`; an unawaited failing `Future` or an error in a `listen` callback is uncaught.
- Uncaught error goes to nearest zone with handler (`runZonedGuarded`, `ZoneSpecification(handleUncaughtError:)`); `runZoned` without one passes to parent; root hands to platform (`PlatformDispatcher.instance.onError` in Flutter, console in script).
- Errors do not cross error zones: a future failing in one guarded zone listened to in another never delivers the error; the listener waits forever. Create and await a future in the same error zone.
- A guarded zone keeps running after catching an error (unlike a `try` block).
- In a Flutter app, root handlers in `main` replace a zone around `runApp`. If a zone is used anyway, `WidgetsFlutterBinding.ensureInitialized()` and `runApp` must run in the same zone or Flutter warns of a zone mismatch.
- Zones carry values: `runZoned(body, zoneValues: {#requestId: id})`, `Zone.current[#requestId]`; this is how `package:clock` (`withClock`) and `fakeAsync` swap time in tests. In app code pass parameters instead: a zone value is a hidden global.
- `ZoneSpecification(print: ...)` captures `print` (testing scripts); `createTimer`, `scheduleMicrotask`, `run` hooks wrap timers/microtasks/callbacks for profiling/tracing.
Rust: Flutter-only concept, no Rust equivalent. Closest analogues: `tracing` spans (`Span::in_scope`, `Instrument`) for async context values/tracing; `tokio::task_local!` for task-scoped values (but pass parameters instead, same advice); `tokio::time::pause` replaces the clock swap; `std::panic::set_hook` plus `JoinHandle::await` replace the uncaught-error handler. Lesson to keep: do not let errors escape detached tasks.

## Errors and exceptions

- `Error` = bug the caller could have avoided (documented "must"/"must not" condition checkable before the call: `ArgumentError`, `StateError`, `RangeError`, `UnsupportedError`). Failure whose cause is outside the program and uncheckable first (network, file, server answer, user input) = `Exception`. Detail: "Errors" in repositories.md, "Expected and unexpected errors" in controllers.md (not in my files).
  Rust: Same split: `Result<_, E>` for environment failures; `panic!` (or `assert!`) for violated preconditions/invariants. Provide `try_` variants where a precondition is checkable by the caller.
- Throw only subtypes of `Exception` or `Error`, never `String`/map/record (`only_throw_errors` lint). `throw Exception('text')` creates private `_Exception` that no `on` can tell apart; give reacting failures a named type (`final class XException implements Exception`) with `toString()`; `FormatException` for bad input, `TimeoutException` for timeout.
  Rust: `#[derive(thiserror::Error, Debug)] enum XError { ... }` with `#[error("...")]` Display. Never `Result<_, String>` or `Box<dyn Error>` in libraries (`anyhow::Error` only in the binary). `FormatException` -> a `Parse`/`Decode` variant wrapping `serde_json::Error`; `TimeoutException` -> `tokio::time::error::Elapsed` mapped to a `Timeout` variant (`tokio::time::timeout`).
- A class that `extends Error` records stack trace at first throw; an `Exception` or `implements Error` records none; the trace exists only in `catch (error, stackTrace)`: bind it where logged or wrapped; wrap with `Error.throwWithStackTrace`.
  Rust: Errors carry no trace by default. Use `anyhow` (captures backtrace when `RUST_BACKTRACE`/`RUST_LIB_BACKTRACE` is set) at the top level, or `std::backtrace::Backtrace` in a field, or `color-eyre`. Rewrapping keeps the chain via `#[source]`/`#[from]` (no `throwWithStackTrace` needed). Panics: `std::panic::set_hook` gets location/backtrace.
- Do not catch `Error` subtype by name (`on StateError`, `on TypeError`) to carry on (`avoid_catching_errors` lint); only catch-everything places (`on Object`: controller action/`handle`, root handlers) do; one exception: `ParallelWaitError` caught with `// ignore:` plus reason.
  Rust: Do not `catch_unwind` to continue. Only the top-level boundary (task supervisor, thread join, panic hook) observes panics (`JoinHandle::await` returns `Err(JoinError)` with `is_panic()`). `ParallelWaitError` does not exist (try_join returns first error).
- `on` clauses are tried in order, specific before supertype; `on Exception` first makes later `on FormatException` dead (`dead_code_on_catch_subtype`).
  Rust: Applies as-is for `match` arm order on error enums (unreachable pattern warning is automatic); with `thiserror` enums match specific variants first.

## Waiting for several futures

Example: `final (profile, unread) = await (repository.profile(), repository.unreadCount()).wait;`
- `.wait` on a record runs them at once, keeps each type; on a `List<Future<T>>` returns `List<T>`.
  Rust: `let (profile, unread) = tokio::try_join!(repo.profile(), repo.unread_count())?;` (all futures must share one error type, use `.map_err` or a common enum); `futures::future::try_join_all(vec)` for a list; `join_all` for "collect every result".
- `Future.wait([...])` of mixed types returns `List<Object>`; with several failures throws the first and DROPS the others (not reaching catch or zone); waits for all before failing by default (`eagerError: false`).
  Rust: `try_join!` returns the first `Err` and drops (cancels) the rest; `join!` waits for all and gives each `Result`, which is the way to keep every error. `JoinSet` to collect all outcomes.
- On any failure `.wait` throws `ParallelWaitError` holding `values` (null where failed) and `errors` (`AsyncError` each with stack trace); it is an `Error`, so controller would report an expected failure as a bug; catch and rethrow the real failure as itself (`profile_screen_data.dart`; tested: `StateError`/`FormatException` arrive as themselves with own stack trace).
  Rust: Not needed: `try_join!` yields the real error typed. If you need all errors, use `join!` and collect `Result`s manually.
- Never start futures and then await them one after another (`final a = slow(); final b = failsFast(); (await a, await b)`): if `b` fails while waiting on `a`, its error is reported uncaught to the zone AND later caught (checked).
  Rust: Does not occur: futures do not run until polled, so there is no "started" state. The Rust analogue pitfall is the opposite: `let a = a(); let b = b(); a.await; b.await` runs them sequentially. Use `join!`.
- `Future.wait` is fine where every future catches its own errors ("Several services behind one interface", architecture.md).
  Rust: `join!`/`join_all` over futures returning `Result` already; fine.

## Class modifiers

Restrictions apply to code in other libraries; a library = a file (rules use no `part`).

| Declaration | Construct | Extend | Implement | Use for |
| --- | --- | --- | --- | --- |
| `abstract interface class` | no | no | yes | contract: repository, data provider, service |
| `final class` | yes | no | no | implementations, states, exceptions nothing extends |
| `sealed class` | no | no | no | closed family, exhaustive switch |
| `base class` | yes | yes | no | base whose code every subtype inherits (`ExpectedException`) |
| `interface class` | yes | no | yes | rarely: concrete class others may only reimplement |
| `mixin class` | yes | yes | yes | class also mixed in with `with` |

- A subtype of `base`/`final` must itself be `base`, `final`, or `sealed` even inside its own library (`subtype_of_base_or_final_is_not_base_final_or_sealed`); there it may still extend/implement a `final` class.
- Every case of a `sealed` class is declared in its library; another file cannot add one (so exhaustive).
- A test is another library, so it cannot implement a `final`/`base` class: mock the `abstract interface class` (see mocktail section).
Rust: Table maps to: `abstract interface class` -> `trait` (object-safe if used as `dyn`); `final class` -> `struct` (no inheritance exists); `sealed class` -> `enum` (closed, exhaustive `match`); `base`/`mixin class` -> trait with default methods or composition. Sealed-trait pattern (private supertrait) when a trait must be closed. Tests CAN implement a trait for a fake within the test crate/module, so the "final blocks mocking" problem does not exist; just depend on traits not concrete structs.

## Hooks for subclasses

Fact: a private name belongs to its library; `_write` in another file is a different name, so a private abstract member cannot be implemented from another file; compiles with no diagnostic, the base-class call throws `NoSuchMethodError` at run time (checked). Fix: public hook marked with `package:meta` annotations (re-exported by `flutter/foundation.dart`).
Example `Exporter`: `@nonVirtual Future<void> export(rows)` does shared checks then calls `@protected @visibleForOverriding Future<void> write(rows)`; calls to `write` through `Exporter` from outside a subclass are reported (`invalid_use_of_protected_member`, `invalid_use_of_visible_for_overriding_member`); `@nonVirtual` stops overriding `export`; call through subclass's own type reported only when its override repeats the annotations.
Where no shared code is needed prefer `abstract interface class` plus composition ("Interfaces and constructor injection", dependencies.md).
Rust: Flutter-only, no Rust equivalent (no subclass/override). Equivalent of the example: `trait Exporter { fn write(&self, rows: &[String]) -> Result<()>; }` plus a free function or an extension trait / provided method `fn export(&self, rows) { if rows.is_empty() { return Ok(()) } self.write(rows) }` (not overridable if defined as a free generic function `fn export<E: Exporter>(e: &E, ...)`). The Rust compiler rejects a missing method, so the silent runtime `NoSuchMethodError` cannot happen.

## Enums

Enum can carry fields, getters, methods, interfaces (`order_status.dart`):
- Outside-visible value (JSON, DB) is a field `code`; parse by lookup in a map built once from `values`; never `toString().split('.')` or `index` (change on rename/reorder). Unknown code from newer server becomes `null`/fallback, not crash. `values.byName(name)` throws `ArgumentError`; `values.asNameMap()[name]` returns `null`.
  Rust: `#[derive(Serialize, Deserialize)] #[serde(rename_all = "snake_case")]` or per-variant `#[serde(rename = "pending")]`; unknown code tolerant: add `#[serde(other)] Unknown` variant (unit variant) for forward compatibility, or `Option<OrderStatus>` with a custom `deserialize_with`. `strum` (`EnumString`, `Display`) optional (0.28.0, active). Do not rely on discriminant `as u8` for storage.
- Behaviour per value is an exhaustive `switch` expression in a getter, not hand-written `map`/`maybeMap`: a new value fails to compile where not handled.
  Rust: `impl OrderStatus { fn is_final(self) -> bool { match self { Shipped | Cancelled => true, Pending | Paid => false } } }`, no `_`.
- Interfaces are implemented, not mixed in: `enum X implements Comparable<X>` (`with Comparable<X>` fails on Dart 3).
  Rust: `#[derive(PartialEq, Eq, PartialOrd, Ord)]` orders by declaration order (matches `index.compareTo`); doc that order is declaration order.
- Leave `toString()` alone (for logs); keep user-facing labels out of the enum: localized, so the widget maps value to `Localization.of(context)` text with a `switch`.
  Rust: Keep `Display` for logging only (or derive `Debug`); user text via an i18n layer (`fluent`/`rust-i18n`, not verified) in the UI layer with a `match`. Depends on GUI toolkit.
- Example `OrderStatus`: values `pending/paid/shipped/cancelled` with `code`, static `_byCode` map, `tryParse(String?)` returning null, `isFinal` via exhaustive switch, `compareTo` by `index`.

## Value types with extension types

Extension type wraps a value with its own API at no run-time cost (`value_types.dart`). Two uses:
- A date without a time (birthday, due date): `DateTime` always has time and zone; a birthday stored as local midnight and sent as UTC moves a day earlier for users east of Greenwich. `Date` keeps only the day; constructors drop the time; two dates of the same day equal; stored/sent as `YYYY-MM-DD`; build in UTC so day arithmetic avoids DST; wrapping a `DateTime` as is (`implements DateTime`) keeps hours and two "dates" of one day differ.
  Rust: `chrono::NaiveDate` (0.4.46, active) or `time::Date` (0.3.55) or `jiff::civil::Date` (1.1.1); all are date-only types, ISO `YYYY-MM-DD` by default via serde. Pick one date crate project-wide. For NoSleep (Reddit gives UNIX `created_utc` seconds): a UTC instant (`DateTime<Utc>`/`jiff::Timestamp`) is what is needed; use naive dates only for date-only values.
- A set of flags in one `int` (`PasswordIssues`): constants `1 << n`, `|` to combine, `contains` to test; no list, no allocation, compares/stores as a number.
  Rust: newtype struct (`struct PasswordIssues(u8)`) with `const` flags and `BitOr` impl, or the `bitflags` crate (not verified, would need check before recommending).
General: extension types = Rust newtype pattern (`struct UserId(u64)`), zero cost with `#[repr(transparent)]` where needed.

## `Never`

- Bottom type: no value has it; `void` = completes and returns nothing, `Never` = does not complete normally. Example `Never unreachable(String message) => throw StateError(message);` then `if (value == null) unreachable(...); return value + 1;` promotes `value` to `int`.
- The analyzer marks code after as dead and promotes types; a body that could still return is a compile error ("body might complete normally").
- Use it for helpers that throw (`fail`, `unauthorized`), `exit(code)` wrappers, an isolate's last call (`Isolate.exit`).
Rust: Applies as-is: `fn unreachable_msg(m: &str) -> ! { panic!("{m}") }`; the compiler also treats code after as unreachable and types the diverging branch as any type. `std::process::exit` returns `!`. Prefer `let Some(v) = value else { unreachable!() };`.

## Names with `$`

- `$` as hierarchy separator: `ProductsScreen$Filters`, `_ProductsScreen$Filters$Chips`, `Products$IdleState` (sealed cases), `ChatRepository$HttpImpl$V1`; double click selects one part.
  Rust: Flutter-only naming convention (Rust names use `UpperCamelCase`/`snake_case`, `$` is illegal). Equivalent: modules (`products::filters::Chips`) or enum variants (`ProductsState::Idle`); `clippy::module_name_repetitions` warns on repeated prefixes.
- Leading `$` for helpers not for general use (`$initializeApp`, `$MutableDependencies`); with `_$` marks backing field of a cached value: `Future<Settings>? _$settings; Future<Settings> settings() => _$settings ??= _repository.fetchSettings();` (keeps a failed fetch, see Cached futures).
  Rust: Use `pub(crate)`/private modules or `#[doc(hidden)]` for internal helpers; cached value = `OnceCell`.
- Generated code uses `_$` too (`_$ExampleFromJson`, freezed's `_$Example`); do not hand-write colliding names.
  Rust: Not applicable (macros hygiene; derive-generated items live in hidden impls).

## Cached futures

- A `Future` in a field shares one attempt among all callers (start-up value, settings fetch) but also stores a failure: with `late final Future<Settings> settings = _load();` or `_$settings ??= _load()` a failed `_load` is the answer forever (checked: two reads, one call, two errors).
  Rust: `tokio::sync::OnceCell<T>::get_or_try_init(|| async { load().await })`: concurrent callers share one attempt; on `Err` the cell stays empty so the next call retries. Exactly the desired behavior. `futures::future::Shared` DOES cache failure (clone of the output), like the Dart footgun.
- For something that can fail and should be retried (connection, download, token), clear the field on failure: `LazyFuture` (Examples) does, still sharing one attempt between concurrent callers (checked).
  Rust: same `OnceCell::get_or_try_init`; for a refresh token style share see `AuthSession` in security Part.
- Do not start async work in a constructor and keep the `Future` (`Client() : _ready = _connect();`): unawaited, its error is uncaught and goes to the zone (checked). Start it in a method the owner awaits (`open()`, `load()`) or an init step; constructors stay synchronous.
  Rust: Applies as-is: `Client::new()` is sync; `async fn connect(self) -> Result<Client>` or `Client::open().await`. Do not `tokio::spawn` in `new()` without keeping the `JoinHandle`.
- Lazy creation is for something expensive and rarely needed (native library, large model), held by its owner; not a reason for a global.
  Rust: `OnceLock`/`LazyLock` held in a struct field; avoid `static` globals except for truly process-wide data.
- A top-level/static variable with initializer runs it at first read, not at startup, once per isolate; if the initializer throws, nothing is stored and next read runs it again (as `late final` with initializer; checked), the opposite of a stored `Future`. An initializer that registers something (handler, plugin) does nothing until read: do that in an initialization step.
  Rust: `static X: LazyLock<T>` initialises at first access once per process; a panic in the initializer poisons it (LazyLock: subsequent access panics), unlike Dart. Registration side effects belong in `main`/an `init()` function.
- Example `LazyFuture<T>`: `_future ??= _create().onError(...)` clearing `_future = null` on error and rethrowing with `Error.throwWithStackTrace`.
  Rust: replace the class with `OnceCell` (above); no custom type needed.

## Debug-only code

- `assert` statements are not executed in profile/release and their argument is not evaluated; a closure inside runs a block in debug only: `assert(() { _checkSorted(items); return true; }());`. Use for checks too expensive/noisy for release (invariant over a whole list, debug label, console warning); framework does the same (`debugCheckHasMaterial`). Never put a needed side effect in it.
- `if (kDebugMode) { ... }` (`package:flutter/foundation.dart`) also debug-only, reads plainer; `kDebugMode` is `const` so block is removed from release builds. Use in Flutter; `assert` form works in plain Dart (`dart test` and `dart run --enable-asserts` turn asserts on).
Rust: `debug_assert!(cond)` / `debug_assert_eq!` (compiled out in release unless `debug-assertions = true` in the profile), `#[cfg(debug_assertions)] { ... }` for blocks, `cfg!(debug_assertions)` as a const bool. Same rule: no needed side effect. Note `cargo test` builds with debug assertions on.

## Sorting

- Comparator returns `a.compareTo(b)` (or `b.compareTo(a)` descending), never `a - b`: subtraction overflows for large `int`s on native (checked: `[maxInt, -maxInt, 0, 5]..sort((a, b) => b - a)` gives wrong order).
  Rust: `a.cmp(b)`/`b.cmp(a)`/`Reverse`; for floats `a.total_cmp(&b)`. `a - b` overflow panics in debug and wraps in release; same rule.
- `List.sort` is not stable (doc; checked: 100 records sorted on a key with 3 values lost original order). Break ties with a second key (id, original index) or use `mergeSort` from `package:collection`.
  Rust: `Vec::sort_by`/`sort_by_key` ARE stable (no workaround needed); `sort_unstable_by` is not. Example `switch (a.priority.compareTo(b.priority)) { 0 => a.id.compareTo(b.id), final order => order }` becomes `a.priority.cmp(&b.priority).then_with(|| a.id.cmp(&b.id))`.

## Collections

- `const` collections cannot change: compile with `add`/`[]=` but throw `UnsupportedError` at run time. Trap: default `Filter({this.tags = const []})` then `filter.tags.add(tag)` (checked). `final` only stops reassignment. Copy before changing: `[...tags, tag]`.
  Rust: Not applicable: mutability is typed (`&mut`, `mut`); `const`/`static` data cannot be mutated.
- Copying: `List.of(xs)`, `[...xs]`, `xs.toList()` keep type; `List.from(xs)` takes `Iterable<dynamic>`, without type arg returns `List<dynamic>`, `List<int>.from(objects)` casts at run time and throws `TypeError` (checked). Filter by type with `whereType<T>()`; `cast<T>()` gives a view.
  Rust: Not applicable (static types); `iter().filter_map(|x| x.downcast_ref::<T>())` only for `dyn Any`, and avoid `Any`.
- Loops: `for (final x in xs)`. `forEach` does not wait for an `async` function literal (checked), and `break`/`return` cannot leave it. Lints `avoid_function_literals_in_foreach_calls`; `prefer_foreach` asks for `xs.forEach(f)` when a `for` loop only calls a tear-off.
  Rust: `for x in xs`. Async in loops: `for x in xs { f(x).await; }` (sequential) or `futures::stream::iter(xs).for_each_concurrent(n, ...)`/`buffer_unordered(n)` (bounded concurrency). `Iterator::for_each` with a closure cannot `.await`.
- Deep data: Dart has no tail-call elimination; recursion over data of uncontrolled depth (JSON tree from server, folder tree) can end in `StackOverflowError` (checked: ~20,000 calls overflowed on main isolate). Walk with a loop and explicit stack (`List`/`Queue`).
  Rust: STRONGLY relevant for the Reddit comment tree: Rust also has no guaranteed TCO and a stack overflow ABORTS the process (not catchable). Flatten comments iteratively (`Vec` stack / `VecDeque`), keep `depth: u16` in a flat `Vec<Row>`. `serde_json` has a recursion limit of 128 by default, so deeply nested comment JSON from Reddit (depth can exceed that) can fail to parse; either `disable_recursion_limit` with `serde_stacker`, or use `serde_json::Value`-free iterative parse. (serde_stacker not verified on crates.io; check before recommending.) Also derived `Drop` of deep boxed trees recurses; flatten.

## Strings and text length

A `String` is a sequence of UTF-16 code units; `length`, indexes, `substring` count those. Table (checked): `'😀'` length 2, runes 1, UTF-8 bytes 4, graphemes 1; `'👨‍👩‍👧'` length 8, runes 5, UTF-8 bytes 18, graphemes 1.
- Anything the user sees or counts (length limit, counter, shortened name/preview, first letter for avatar) uses grapheme clusters via `characters` (re-exported by `flutter/widgets.dart`): `text.characters.length`, `.take(n).toString()`, `.first` on non-empty. `TextField(maxLength:)` and `LengthLimitingTextInputFormatter` already count this way.
  Rust: `unicode-segmentation` (1.14.0, active): `s.graphemes(true).count()`, `.take(n).collect::<String>()`, `.next()`. Rust `len()` counts UTF-8 bytes. For layout width/ellipsis the GUI toolkit's text shaper decides (depends on toolkit).
- `length`/`substring` only for text the program controls (ids, ASCII codes, protocol fields). Cutting by code units can end in half a surrogate pair (`'Hi😀'.substring(0, 3)`); `utf8.encode` turns the half into U+FFFD, silently changing data (checked).
  Rust: Rust cannot hold half a surrogate (UTF-8, slicing off a char boundary panics); use `is_char_boundary`/`char_indices`/`floor_char_boundary` (not stable, check) for byte truncation. Related to post titles/previews in NoSleep.
- Bytes from outside decoded as UTF-8 explicitly ("Decoding response bodies", repositories.md).
  Rust: `String::from_utf8`/`from_utf8_lossy`; `reqwest`'s `.text()` decodes using charset header (default UTF-8); prefer `.json::<T>()`.

## Null checks without `!`

- Private final field is promoted after a null check (Dart 3.2): `_value != null ? _value + 1 : 0` compiles. Public field or getter is not (another library could override with a getter answering differently on second read); do not add `!` to silence it:
  `if (widget.user case final user?) greet(user);` / `final next = switch (state.count) { final count? => count + 1, null => 0 };` / `final user = widget.user; if (user != null) greet(user);`
- `!` is for a value that cannot be null because of an invariant the code itself keeps, not for one "checked above".
Rust: Applies as-is, enforced by `Option<T>`: `if let Some(user) = &self.user { greet(user) }`, `match self.count { Some(c) => c + 1, None => 0 }`, `.map_or`, `let ... else`. `.unwrap()` allowed only for invariants (prefer `expect("invariant: ...")`); `clippy::unwrap_used` lint can enforce.

## Records

- Record for a few values one function returns together: `(List<Product>, int total)`. Name fields when more than two or types unclear. Used in more than one signature: `typedef` with doc (`typedef TokenPair = ({String access, String refresh});`).
- `final class` when value has behaviour, needs per-field docs, crosses JSON/DB, or travels through layers.
- `==` compares fields with their own `==`, named fields in any order (`(a: 1, b: 2) == (b: 2, a: 1)` true). A `List`/`Map` field compares by identity: `([1], 1) == ([1], 1)` false (checked). So a selector record holding a list notifies for every new list (see "Rebuilding on one part of a notifier", widgets.md) and never for in-place change: select length or a value.
- Swap: `(a, b) = (b, a);`.
Rust: Tuples for 2-3 values returned; a named `struct` otherwise (`type TokenPair = (String, String)` only for tiny cases; prefer `struct TokenPair { access, refresh }`). Rust tuples/structs derive `PartialEq` structurally and `Vec` compares by CONTENT (opposite of Dart's identity trap), so selector change-detection compares deeply (cost) unless you use `Arc::ptr_eq`/a version counter. Swap: `std::mem::swap(&mut a, &mut b)` or `(a, b) = (b, a)` (stable destructuring assignment). Selector/notifier ties to the GUI toolkit.

## Platform-specific code

Fact: when web and native need different code (files, processes, JS API), each gets its own file and a conditional export picks one at compile time:
```
// device_name.dart
export 'device_name_stub.dart'
    if (dart.library.js_interop) 'device_name_js.dart'
    if (dart.library.io) 'device_name_vm.dart';
```
`device_name_stub.dart` throws `UnsupportedError('No implementation for this platform')`; `device_name_js.dart` returns `'web'`; `device_name_vm.dart` is the only file importing `dart:io` and does `switch (io.Platform.operatingSystem) { 'android' => 'Android', 'ios' => 'iOS', final other => other }`.
- Every file exposes the same declarations; the compiler checks each against callers only on its own platform; keep in step by hand.
- With two targets the stub can go: `export 'device_name_vm.dart' if (dart.library.js_interop) 'device_name_js.dart';`.
- Test for `dart.library.js_interop` (web, both compilers), not old `dart.library.html`.
- Inside the `dart:io` file branch with `io.Platform.isAndroid`, `isIOS`, `isMacOS`...; rest of the app never imports `dart:io` for that.
- UI decisions (which widget, which gesture) use `defaultTargetPlatform`, which a test overrides with `debugDefaultTargetPlatformOverride` and which works on web.
Rust: `#[cfg(target_arch = "wasm32")] mod imp_web; #[cfg(not(target_arch = "wasm32"))] mod imp_native; pub use imp::*;` or `#[cfg_attr(target_arch = "wasm32", path = "x_web.rs")]`. Unlike Dart, the compiler checks every cfg branch signature only on its own target too, so add a CI check per target (`cargo check --target wasm32-unknown-unknown`, `--target aarch64-linux-android`). Prefer a trait plus one impl per target to keep the same API. Runtime UI-level platform detection depends on the GUI toolkit (see Open questions).

## Patterns

A pattern checks a value has a shape and binds named parts; works in `switch` statements/expressions, `if-case`, `for`, variable declarations and assignments.

| Pattern | Example | Matches | Rust equivalent |
| --- | --- | --- | --- |
| Constant | `'ok'`, `404`, `null` | equal value | literal patterns, `None` |
| Variable | `final int id`, `var name` | anything, binding it | `id`, `ref name` binding |
| Wildcard | `_`, `int _` | anything, binds nothing | `_` |
| Relational | `== 0`, `< 10`, `>= 200` | comparison holds | range patterns `0..=9`, `200..`, or `if` guard |
| Logical-or / -and | `'a' \|\| 'b'`, `> 0 && < 10` | either / both | `'a' \| 'b'`; and = ranges or guard |
| Null-check | `final String name?` | non-null, typed non-null | `Some(name)` |
| Null-assert | `final name!` | non-null, throws on null | `.expect()`/`unwrap` (bug only) |
| Cast | `final int id as num` | cast, throws if not | `as`/`try_from` (explicit conversion) |
| Record | `(final x, _, final z)`, `(:name, :age)` | record of that shape | tuple/struct patterns `(x, _, z)`, `Person { name, age }` |
| Object | `Product(:id, price: > 0)` | instance with those getters | struct pattern `Product { id, price: 1.. , .. }` |
| List | `[final first, ...]`, `[_, _]` | list of that length, rest | slice patterns `[first, ..]`, `[_, _]` |
| Map | `{'id': final int id}` | map with keys (others allowed) | no map pattern; use serde structs, or `map.get("id")` + `if let` |

- `!` in a pattern is null-assert, not "not"; no negation pattern (use `!=` or `when`).
  Rust: `!matches!(x, Pat)` or guard; `matches!` macro for boolean checks.

### Where they help
- **States:** widget switches over a controller's sealed state, compiler checks every state handled. Example arms: `Products$ProcessingState(:final products) when products.isEmpty => Spinner`, `Products$IdleState(:final products) || Products$SuccessfulState(:final products) when products.isEmpty => EmptyView`, then all four states `=> ProductsList(products: state.products)`. (Error shown by `listener`, not here: controllers.md.)
  Rust: `enum ProductsState { Idle{products}, Processing{products}, Successful{products}, Error{products, error} }` and `match state { Processing { products } if products.is_empty() => spinner(), Idle { products } | Successful { products } if products.is_empty() => empty_view(), _ ... }` (write all variants, no wildcard). Tie to UI toolkit's reactive model (see Open questions).
- **JSON in converters:** map pattern checks keys/types at once and binds; mismatch falls through to a clear error instead of a cast error deep inside: `Product convert(Map<String, Object?> json) => switch (json) { {'id': final int id, 'name': final String name, 'price': final num price} => Product(...), _ => throw FormatException('Not a product', json) };`. Required fields in the pattern; optional read beside it with default (`isPrimary: json['is_primary'] == true`); dates parsed after the match inside the same error handling (`DateTime.parse` throws `FormatException`). Non-matching response = bad input, throw `FormatException` with the data, not `ArgumentError`.
  Rust: `#[derive(Deserialize)] struct Product { id: i64, name: String, price: f64 }` with `serde_json::from_slice::<Product>(&bytes)` mapping `serde_json::Error` to `ApiError::Decode`. Optional: `#[serde(default)]`, `Option<T>`; dates: `chrono` serde or `#[serde(with = ...)]`. Reddit specifics for NoSleep: fields may be `false` or a string (e.g. `edited`, `replies` is `""` or an object): use an untagged enum (`#[serde(untagged)]`) or a custom deserializer. Do not unwrap.
- **Destructuring:** `final (:name, :age) = person; final (products, total) = await _repository.products(page: 1); for (final MapEntry(:key, :value) in counts.entries) print('$key: $value');`
  Rust: `let Person { name, age } = person; let (products, total) = repo.products(1).await?; for (key, value) in &counts { println!("{key}: {value}"); }`
- **Guards:** `when` adds a condition to a case.
  Rust: `Pat if cond =>`.

### Rules
- Without a `sealed` (or enum) type a `switch` needs a `_` arm; with one leave it out so adding a variant breaks the build where it must be handled.
  Rust: Same; do not write `_ =>` on own enums.
- Prefer `switch` expressions for values and statements for side effects; a statement's cases do not fall through, no `break` after a non-empty case.
  Rust: `match` is an expression; no fallthrough.
- In a widget tree, a closure called on the spot (`child: () { switch ... }()`) is the pre-Dart-3 way: write a `switch` expression, an `if`/`else` collection element, or a small widget class; the closure is rebuilt each build and hides an unnamed branch.
  Rust: Flutter-only specifics; in Rust use `match` expressions inline or small view functions. Syntax depends on toolkit macro/builder (e.g. `rsx!`, `view!`).
- Cast (`as`) and null-assert (`!`) patterns throw on mismatch: only where mismatch is a bug; use checking patterns (`final int id`, `?`) where it is input.
  Rust: `unwrap`/`expect`/`as` only for invariants; `TryFrom`, `if let` for input.
- A record pattern matches only a record of exactly its shape (same positional count and names, no `...` rest); `(String _, int age)` never matches a 3-field record so the `switch` takes another arm; analyzer only warns `pattern_never_matches_value_type` (checked): treat as error.
  Rust: Shape mismatches are hard compile errors; nothing to do.
- A `sealed` family is for a closed set of variants many places handle (states, events, JSON variants): a new variant is a compile error at every `switch`. An `is` chain over an open type lets a new subtype compile and fall into default (checked: no diagnostic). For an open set features add to (commands, handlers by name) put behaviour on the type (interface method) or in a map from key to handler so adding one changes no existing code.
  Rust: closed set = `enum`; open set = trait objects (`Box<dyn Command>`) or `HashMap<&'static str, Handler>` registry.

### Examples (each example's point)
- `patterns.dart`: `sealed class ResponseBody` with `StringResponseBody`, `BytesResponseBody`, `MapResponseBody`; `decode(ResponseBody)` switch with no `_` arm (adding a body type fails to compile); `_utf8Json = utf8.decoder.fuse(json.decoder)` decodes UTF-8 bytes to JSON in one pass without an intermediate string; `_object(Object?)` returns a map or throws `FormatException('Not a JSON object', json)`; `productFromJson` map-pattern conversion with `FormatException('Not a product', json)`; `describe(int statusCode)` switch with relational and `||` patterns: `>= 200 && < 300 => 'success'`, `401 || 403 => 'not allowed'`, `>= 400 && < 500 => 'client error'`, `>= 500 => 'server error'`, `_ => 'unexpected'`; `summary` destructures a record `({String name, int age})` and a `(int, int, int)` ignoring the middle with `_`.
  Rust: `enum ResponseBody { Text(String), Bytes(Vec<u8>), Map(serde_json::Map<..>) }`; `serde_json::from_slice(&bytes)` already decodes UTF-8 bytes in one pass (no intermediate String); status code: `match status { 200..=299 => "success", 401 | 403 => "not allowed", 400..=499 => "client error", 500.. => "server error", _ => "unexpected" }`.
- `profile_screen_data.dart`: `loadProfileScreen(IProfileRepository)` runs `repository.profile()` and `repository.unreadCount()` as `(a, b).wait`, catches `ParallelWaitError<(Profile?, int?), (AsyncError?, AsyncError?)>` (with `// ignore: avoid_catching_errors, ParallelWaitError only wraps the real failures.`), picks the first non-null error and `Error.throwWithStackTrace(first.error, first.stackTrace)` so the real failure reaches the caller as itself.
  Rust: `tokio::try_join!(repo.profile(), repo.unread_count())` returns the typed error directly; no wrapper to unwrap. `IProfileRepository` = `trait ProfileRepository`.
- `value_types.dart`: `Date` extension type (UTC `DateTime` inside, `Date.of(moment)`, `tryParse` accepting only length-10 `YYYY-MM-DD`, `toIso()` with `padLeft`, `differenceInDays`, `isBefore`) and `PasswordIssues` bit flags (`none`, `tooShort = 1<<0`, `mismatch = 1<<1`, `contains`, `operator |`, `isEmpty`).
  Rust: `chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")` (strict) and a `bitflags!`/newtype for flags.
- `lazy_future.dart`: `LazyFuture<T>` (see Cached futures).
  Rust: `tokio::sync::OnceCell`.

---------------------------------------------------------------------------------------------------
# PART 2: security.md
---------------------------------------------------------------------------------------------------

Project context for NoSleep: the app reads PUBLIC Reddit data and files a GitHub issue; most auth/token sections apply only if a Reddit OAuth login or a GitHub token is added. The GitHub issue form is the main secret risk (see Secrets).

## Rules

1. Everything in the app can be read: code, strings, assets, `--dart-define` values. Secrets and logic that must stay hidden live on the server. (See "What an installed app gives away".)
   Rust: Applies as-is, and more: Rust binaries contain string literals in `.rodata`; `strings` finds them. Nothing secret in the binary or in WASM (WASM is trivially downloadable).
2. Name the threat before adding protection (who, what access, to get what). A package with "secure" in its name added without reading it is not protection. Ask what changes if it is not there.
   Rust: Applies as-is. Same for crates named `secure-*`: read them, check `cargo vet`/RustSec.
3. Checks protecting something (PIN attempts, paid features, roles, limits) are made by the server; same check in the app only for UI.
   Rust: Applies as-is.
4. Sign-up password rules checked by the server; app check only explains early. NIST SP 800-63B asks for length and a check against known-breached passwords, not composition rules; `String.length` counts UTF-16 units, count `password.characters.length` (checked: `'Ann👨‍👩‍👧'` has `length` 11 and 4 characters).
   Rust: Applies as-is. Count graphemes with `unicode-segmentation`, not `.len()` (bytes). Not relevant to NoSleep unless adding accounts.
5. Never log passwords, tokens, card data, personal data: not to console, file, Crashlytics, Sentry. Logs and crash reports are read by more people than the database. Analytics too: no email/phone/name/typed text in event parameter or `setUserId` (Google Analytics forbids); send app's opaque user id.
   Rust: Applies as-is. Types: wrap secrets in `secrecy::SecretString` (0.10.3; STALE, last update 2024-10, still widely used, 230M downloads; alternative: hand-rolled newtype with redacted `Debug` plus `zeroize` 1.9.2) so `Debug`/`tracing` never print them. `tracing` field filtering.
6. Tokens read from storage once into memory; HTTP client's auth middleware takes from memory, never reads storage or crosses a platform channel per request. (See Tokens.)
   Rust: Applies as-is: an `Arc<AuthSession>` (with `tokio::sync::RwLock`/`arc-swap` 1.9.5 for cheap reads) used by a `reqwest-middleware`-style layer or a hand-written `fn authorize(req)`.
7. One object owns tokens (`AuthSession`); middleware and everything else ask it and keep no copy. State widgets rebuild on holds the user, never tokens.
   Rust: Applies as-is: single owner struct; UI state holds `User`, never `Tokens`.
8. Sign-out forgets tokens on device first, always; telling the server is best-effort and never awaited.
   Rust: Applies as-is: clear memory, `keyring` entry delete, then `tokio::spawn` the revoke (log failure).
9. Sign-in with Google/Apple/any OAuth provider via system browser with PKCE, never a `WebView`; session arrives on the authentication stream, not as the sign-in method's result.
   Rust: `oauth2` crate (5.0.0; STALE: last release 2025-01-21, ~23 months, but yanked=no, 72M downloads; consider `openidconnect` 4.1.0 which is current for OIDC providers, or hand-roll PKCE with `sha2` 0.11.3 + `base64` 0.23.1 + `rand`). Open the system browser with the `open` crate (not verified) or the toolkit's API; loopback redirect listener for desktop; `tokio::sync::watch`/`broadcast` for the auth state stream. Reddit uses OAuth2 (installed-app flow, no PKCE support historically: check Reddit docs before relying; not verified).
10. A wrong password or taken email is an answer, not a failure: shown to user, not sent to crash reporter. (See Expected errors.)
    Rust: Applies as-is: distinguish `ExpectedError` variants (server rejection) from bugs; only the latter go to the crash sink.
11. The refresh token goes to Keychain or Keystore, never to `SharedPreferences` or plain file. (See Storing tokens.)
    Rust: `keyring` 4.2.0 (active, updated 2026-08) maps to macOS Keychain, Windows Credential Manager, Linux Secret Service/keyutils. Android and web are NOT supported by `keyring` as a plain desktop crate (check Android specifics; Android needs JNI to Keystore). Web: no safe storage (see Storing tokens).
12. Biometrics unlock a key, not a boolean: `local_auth` alone protects nothing. (See Biometrics.)
    Rust: Platform-specific, no cross-platform crate verified; needs JNI (Android BiometricPrompt+Keystore) or Swift interop; not relevant to NoSleep.
13. Apps commit `pubspec.lock`, CI runs `flutter pub get --enforce-lockfile`, every lockfile change reviewed. (See Dependencies.)
    Rust: Commit `Cargo.lock` for binaries; CI `cargo build --locked` / `cargo test --locked`; review `Cargo.lock` diffs; `cargo deny`/`cargo audit`/`cargo vet`.

## What an installed app gives away

Facts: APK unpacks with `apktool d app.apk`:
- `assets/flutter_assets/`: every asset as it is, `.env` and JSON configs included.
- `lib/<abi>/libapp.so`: compiled Dart with all string literals plain; `strings`, Blutter, reFlutter read them: URLs, keys, `--dart-define` values (same literals as hard-coded `const`). Checked: a define built with `--obfuscate` is still plain text in the snapshot while class names are gone.
- `lib/<abi>/libflutter.so`: engine, same in every app built with that Flutter.
- Android side (`AndroidManifest.xml`, `MainActivity.kt`, plugins' Kotlin/Java) opens in `jadx` as readable source: a maps key in `<meta-data>` or Kotlin is as visible as in Dart. iOS: `Info.plist` and resources are plain files in the `.ipa`.
- Blutter rebuilds Dart from `libapp.so`: one file per library, project folder structure, every class/method/field name, machine code per method. Fed to an AI model a non-obfuscated build comes back as a close copy of source. With `--obfuscate` files/classes get random names (`aag.dart`, `_bZ`); much harder; strings stay readable either way.
- iOS: defines written to `ios/Flutter/Generated.xcconfig` (build machine, gitignored); reach `Info.plist`/the app only if the project references `$(DART_DEFINES)` there. Web: all in `main.dart.js` and network panel.
- Runtime protection (RASP: `freerasp`, root/jailbreak detection) detects rooted device, debugger, hooking (Frida), modified binary; raises attack cost; itself removed by patching; checks that matter verified by server with Play Integrity or App Attest.
Rust: Same principle. Rust binaries (ELF/PE/Mach-O/APK `.so`/WASM) expose string literals, embedded assets (`include_str!`, `include_bytes!`, `rust-embed`), and, unless stripped, symbol names and paths (`/Users/<name>/...` in panic messages). Mitigations: `[profile.release] strip = "symbols"` (or `"debuginfo"`), `panic = "abort"`, `lto = true`, `codegen-units = 1`, `--remap-path-prefix` (`RUSTFLAGS`) to avoid leaking build paths. Runtime-integrity (RASP) has no standard Rust crate; defer to server-side attestation (Play Integrity / App Attest) if it ever matters (not for NoSleep).

## Secrets

- A value compiled into the app (`--dart-define`, `env.dart`) or shipped as an asset can be read by anyone with the app (unpack, or on web the network panel). `--dart-define` only keeps it out of the repository, not out of the app.
  Rust: `env!("X")`, `option_env!`, `build.rs`-injected consts, `include_str!`: all baked into the binary and readable. Same conclusion.
- Real secrets (payment secret key, DB password, admin token) never go to the client; backend holds them, app calls backend.
  Rust: Applies as-is. NoSleep relevance: the GitHub-issue bug report needs a GitHub write token; a token in the client is extractable. Options: (a) open a prefilled issue URL (`https://github.com/<o>/<r>/issues/new?title=&body=`) in the browser so the user's own session posts it (no secret), (b) a tiny server/edge function holding the token. Verify what the Flutter app does today.
- Keys the client must have (maps key, public analytics key) are public by design: restrict in the provider's console (bundle id/package name plus signing cert, or site domain) and to needed APIs.
  Rust: Applies as-is.
- Fetching a key from your server at run time does not hide it (in memory and traffic). Only a call the server makes on the client's behalf keeps a secret.
  Rust: Applies as-is.

### Secrets in the project folder
Fact: a coding agent works in the project folder and reads whatever is on disk. `.gitignore` keeps a file out of git, not out of the agent's reach; a line in `CLAUDE.md` ("never read .env") or an ignore file is a request, not a lock (an agent asked to run a migration printed the DB password from `.env` into the chat).
Files that are real secrets in a Flutter project:
- `*.jks`/`*.keystore` (Android signing key) and `android/key.properties` (its passwords): together sign a build as you. Use Play App Signing so Google holds the app signing key and a lost upload key can be reset.
- `serviceAccountKey.json` (Firebase Admin SDK): full access to Firestore/Storage past Security Rules; belongs on a server.
- `AuthKey_*.p8` (App Store Connect API and APNs keys), `*.p12`, `*.mobileprovision`.
- `.env` files and code generated from them (`env.g.dart` from `envied`), and `android/local.properties` when API keys are kept there.
- NOT secrets: `google-services.json`, `GoogleService-Info.plist` (API key identifies the Firebase project; access controlled by Security Rules, App Check, IAM; in every installed app anyway). Becomes a secret when the same key allows paid APIs (Gemini, Maps): check API restrictions in Google Cloud Console.
- Keep real ones outside the project folder: keystore in its own folder referenced from `key.properties` by absolute path, or only in CI's secret store; service-account keys on the server.
- Flutter's Android template ignores `key.properties`, `*.jks`, `*.keystore`, `local.properties`; add `serviceAccountKey.json`, `AuthKey_*.p8`, `*.p12`, `*.mobileprovision`, `.env`, `.env.*` with `!.env.example`, `env.g.dart`.
- An agent's deny rules cover its own file tools, not every shell command; do not auto-approve commands in a folder with secrets. Only sure protection is the file not being there.
Rust: Applies as-is for Android signing (`.jks`, `key.properties` if shipping Android via `cargo-apk`/`cargo-ndk`/Gradle), Apple certs (`.p12`, `.p8`, `.mobileprovision` if iOS), `.env`. Add `.env`, `*.jks`, `*.p12`, `*.p8`, `*.mobileprovision`, `secrets/` to `.gitignore`; load runtime config with the `dotenvy` crate only for dev tools (not verified), never into the shipped binary; Cargo registry tokens live in `~/.cargo/credentials.toml` (outside the repo).

## Obfuscation

Fact: `flutter build apk --obfuscate --split-debug-info=build/symbols` (also appbundle, ipa, macos...) replaces class/function/field names in compiled Dart with random ones and writes mapping to `build/symbols`.
- Makes RE slower, not impossible; hides nothing else (strings, assets, defines, native code stay). Use in release builds for what it costs to undo; never count on it for secrets.
- Code depending on names breaks: `runtimeType.toString()`, `Type.toString()` and stack traces return obfuscated names (`flutter build --help` lists `Enum.toString()` too). Never use a type's name as a key, readable log tag, or JSON; store an enum by `.name` and read with `values.asNameMap()` (`preferences_entry.dart`, repositories.md).
- Stack traces from users are unreadable without symbols. Keep `build/symbols` of every release (outside git, with the build's version) and upload to the crash reporter: Sentry with `sentry_dart_plugin`, Crashlytics with `firebase crashlytics:symbols:upload`. By hand: `flutter symbolize -i trace.txt -d build/symbols/app.android-arm64.symbols`.
- Web has no `--obfuscate`: release build is minified; keep source maps (`--source-maps`) for the crash reporter.
Rust: Rust has no name-mangling obfuscation switch; symbol names are present unless stripped. Release profile: `strip = true` (or `"symbols"`), `lto = "fat"`, `panic = "abort"` (also shrinks), `debug = false`, `--remap-path-prefix`. Do NOT use `std::any::type_name` as a key (not guaranteed stable; same trap). For crash symbolication: keep an unstripped build (or `split-debuginfo = "packed"`/`unpacked`, and `strip = "debuginfo"`), store `.dSYM`/`.debug`/`.pdb` per release version, upload to Sentry (`sentry-cli` / `sentry` crate 0.49.6 active). WASM: `wasm-opt`/`wasm-bindgen --remove-name-section`; source maps via bundler (Trunk). Enum persistence by explicit serde names (see Enums). Mark build provenance with `cargo-auditable` 0.7.8 (embeds the dependency list in the binary, so `cargo audit bin` can scan it); this is the supply-chain counterpart, not obfuscation.

## Crash reports

Fact: what leaves the machine, and how it is cleaned. A project with `ErrorUtil` reports through it (`ErrorUtil` over `ErrorHub`, the log `logs.sqlite`, the queue, the sender, the gateway); other reporters keep it and follow the same split; a new project starts with this pipeline. Calling rules in "Reporting an error" (controllers.md).
- **Only an unexpected error goes to the crash reporter.** Network, timeouts, refused access (`APIClientException$Authorization`), server refusal and every other `ExpectedException` stay in the on-machine log (`isExpectedFailure`). A user's switch ("Send crash reports", off until turned on) stops the sender; a developer's own app (developer is owner) sends whenever a reporter is configured.
  Rust: `enum AppError { Expected(ExpectedError), Bug(..) }` or a function `is_expected(&Error) -> bool`; consent flag in settings; `sentry` crate can be initialised only when consent is on (`sentry::init` with `before_send` returning `None` when off).
- **Consent covers only what comes after it.** Log and queue are kept while the switch is off (settings screen and archive show them) but nothing recorded before consent (message, stack, breadcrumbs, count) ever leaves. Store the moment of consent with the setting, give it to the sender, move it when the switch is turned off and on again. An entry from before consent and the same fingerprint recurring after it do not send the earlier occurrence's data. Test both.
  Rust: Applies as-is: store `consented_at: Option<DateTime<Utc>>`; sender filters `entry.first_seen >= consented_at`; tests for both cases.
- **The event holds:** type, cleaned message, stack frames (an obfuscated stack that does not parse goes as one raw string in `extra.stack`: symbolize by hand), time of first occurrence, counter of identical ones, last 100 log lines, app version, platform, environment. `sendDefaultPii` is `false`: no user, no IP, no request/headers. SDK adds its own contexts (OS, Dart runtime, language/time zone, processor count, memory, build mode); path to `package_config.json` removed in `beforeSend`, so no absolute machine path leaves. Paths in text lose the user name (`C:\Users\<name>`, `/Users/<name>`, `/home/<name>`).
  Rust: `sentry` crate: `ClientOptions { send_default_pii: false, before_send: Some(...) }`; scrub in `before_send`; strip build paths with `--remap-path-prefix`.
- **`redactSecrets` runs before the queue, before the log database, and before every archive.** Replaces with `[REDACTED]`:
  - `Bearer ...` and `Authorization: <scheme> ...` (scheme stays);
  - values of fields `token`, `key`, `password`, `pin`, `secret`, `recoveryCode`, with any prefix/suffix (`apiKey`, `pin_code`), quoted or not;
  - keys coding agents/tools print: `sk-ant-...`, `sk-...`, `sk-proj-...`, `ghp_...`, `gho_...`, `github_pat_...`, `AIza...`, `xox[abp]-...`;
  - secrets of the project's own server in free text, in the shape that server issues;
  - user name in paths (`C:\Users\<name>` any case and with doubled `\\` of JSON, `/Users/<name>`, `/home/<name>`; name runs to next separator so `John Smith` goes whole);
  - phone numbers (fields any format, text only with leading `+`) and e-mail.
  Certificate fingerprints, a lone UUID, a sha256 are NOT touched (not secrets; support needs them). A line is cut to 16 KB first so expressions run in linear time on any input. A log line takes at most 1100 characters of raw text before cleaning; when raw was longer, the last 200 characters of the cleaned text are dropped (the cut may have split an e-mail/token/phone the patterns no longer recognize).
  Rust: `regex` 1.13.2 (guaranteed linear time, no catastrophic backtracking; no need for the 16 KB cut for safety but keep a length cap for cost); build a `RegexSet`/`once_cell`/`LazyLock` of patterns; apply at the logging boundary (`tracing` `Layer`/`MakeWriter` wrapper) before any sink. Keep the "drop last 200 chars when truncated" rule (on a char boundary).
- **A new kind of secret** is added to `redact.dart` with a test: a positive case and a look-alike that must stay (`microphone`, `Device is offline`, `sk-learn`).
  Rust: same: unit tests with positive and negative cases; `proptest` 1.12.0 for "never panics, never leaks" properties.
- **The text of every error** is sent in full, after `redactSecrets` (like `captureException` in Sentry, `recordError` in Crashlytics). `HiddenDetailsError` (with `hideDataDetails`) is an opt-in for code whose error text must never leave (a server): app passes it as `hideDetails`. Never put a secret into an exception message: the cleaning is the last net.
  Rust: Same; `thiserror` `#[error]` messages must not interpolate secrets (secrecy types print `[REDACTED]`).
- **Firebase Crashlytics** is a gateway behind the queue like Sentry: queue cleans, splits, counts; gateway only sends (`recordError`). Never assign `FlutterError.onError = FirebaseCrashlytics.instance.recordFlutterFatalError` (or `PlatformDispatcher.instance.onError` the same way): sends the raw error, with no cleaning, no `isExpectedFailure`, no consent. Keep collection off until the user's switch is on (`setCrashlyticsCollectionEnabled`).
  Rust: Flutter/Firebase-only; there is no official Firebase Crashlytics Rust SDK (not verified). Equivalent rule: never wire the panic hook or `sentry`'s `panic` integration straight to the sender; go through the redaction/consent queue (`sentry::ClientOptions::default_integrations = false`, or `before_send`).
- **Never in a log line or an error message:** token, password, API key, card number, a customer's phone. Cleaning is the last net, not the plan.
  Rust: Applies as-is.

## Untrusted input

Fact: everything that comes into the app is checked before use, the own backend included (Burp or patched app can change a response). Covers API responses, deep links and push payloads, platform-channel/intents data, files the user opens, scanned QR codes, text fields.
- JSON parsed with patterns into app models: wrong type or missing field is a `FormatException`, not a crash three screens later.
  Rust: `serde` into typed structs; errors are `Result`. Add length/depth limits (comment tree!). Do not `unwrap` network data.
- A deep link or QR code is a request from a stranger: allow only expected routes, parse params like JSON, never let it pick a URL the app then opens with credentials.
  Rust: `url` crate (2.5.9): parse, check `scheme()`/`host_str()`/path against an allow-list.
- A link from content (chat message, markdown, server field) opened only with allowed scheme (`https`, `mailto`, `tel`): `javascript:`, `intent:`, `file:` reach `url_launcher` as easily as `https:`.
  Rust: NoSleep: Reddit self-text/markdown links and post `url` fields. `Url::parse` then match `scheme()` in `{"https", "http"?, "mailto"}` before calling `open::that`/the toolkit's launcher (the `open` crate not verified).
- Flutter's own widgets draw text, do not run it: `<script>` in a `Text` is text. XSS starts where HTML is rendered: `WebView` with JavaScript on, packages rendering server HTML into a web view, `HtmlElementView`/`innerHTML` on web. Load only own pages, JS off for content, restrict navigation to your hosts.
  Rust: Reddit `selftext_html`/`body_html` are HTML. Prefer rendering Markdown (`pulldown-cmark`, not verified) natively, never inject HTML into a webview/DOM. If a Rust web target (Leptos/Yew/Dioxus) is used, avoid `inner_html`/`dangerous_inner_html` with Reddit content or sanitize with `ammonia` (not verified). Depends on GUI toolkit.
- What the user is entitled to (balance, gold bought, price) comes from the server's answer to an action the server checked, never from a number the app sends.
  Rust: Applies as-is (not relevant to NoSleep).

## Network traffic

Fact: HTTPS encrypts the whole request (path, query, headers, body): nobody on the network reads/changes it unless the device trusts an attacker's CA.
- The device's owner can always read their own traffic (install own CA, system CA on rooted device, or patch app with reFlutter, routes via Burp). They get their own token; a token is not a secret from the user who holds it; the threat is someone else's token taken remotely, which TLS prevents.
  Rust: Applies as-is.
- Every URL is `https`. Android cleartext block and iOS ATS apply to platform networking; `dart:io` opens own sockets so an `http://` base URL simply works in plain text. Reject `http` in the API client outside local development.
  Rust: `reqwest::ClientBuilder::https_only(true)` (reqwest 0.13.5) rejects non-https; Android cleartext policy is separate (`usesCleartextTraffic` in the manifest) but only for platform stacks.
- Never ship `badCertificateCallback = (_, _, _) => true` (or a Dio adapter accepting every cert); trust a development CA in debug builds only.
  Rust: Never `danger_accept_invalid_certs(true)`/`danger_accept_invalid_hostnames(true)` in release; gate behind `cfg(debug_assertions)`; `clippy` has no lint, add a grep in CI.
- Sensitive data does not travel in SMS or push; push says something happened, app fetches details over HTTPS.
  Rust: Applies as-is.
- `dart:io` `HttpClient` trusts platform built-in roots, takes a proxy only from env (`http_proxy`), not the phone's Wi-Fi proxy; hence a Flutter app does not show up in a proxy like a native one. Platform client (`cronet_http`, `cupertino_http`) follows platform proxy/trust settings.
  Rust: `reqwest` default (rustls with `webpki-roots` or native-tls). Choose: `rustls-platform-verifier`/`rustls-native-certs` (not verified) to honour the OS trust store; `reqwest` reads `HTTP(S)_PROXY` env by default and supports system proxy on macOS/Windows. Android: platform trust store needs the platform verifier crate (not verified).
- **Certificate pinning** (trust only your CA or key) also refuses a CA the device trusts but you do not (corporate proxy, malicious profile). Costs a release when the chain changes: pin issuing CA or public key, ship a backup pin, plan rotation. Does not stop the device's owner (patches out). With `dart:io`: `SecurityContext(withTrustedRoots: false)..setTrustedCertificatesBytes(pem)` into `HttpClient(context: ...)`; SDK notes some methods are not implemented on iOS; check pinning on every platform. Use when threat model names such attacker (banking, payments), not by default.
  Rust: Not needed for NoSleep (public data). If wanted: `reqwest::ClientBuilder::tls_built_in_root_certs(false).add_root_certificate(...)` or a custom `rustls::ClientConfig` with a custom verifier (`rustls` 0.23.48).

## Tokens

Fact: access token short-lived (minutes to an hour), goes with every request; refresh token is the session, exchanged for new access tokens. A JWT access token is signed, not encrypted: anyone can read payload (`sub`, `exp`, roles), nobody can change it without the key. App may read `exp` to refresh ahead; deciding what the user may do from claims is the server's job (checks signature; Firebase: `verifyIdToken` in Admin SDK). See "What the server checks".
- One object owns the tokens in memory: `AuthSession`. Auth middleware, sign-in state, and a socket ask it for the token or are called back by it; none keeps a copy. A second copy (cache in middleware fed by a storage stream, tokens in controller's state) is stale after next refresh/sign-out.
  Rust: `struct AuthSession { tokens: tokio::sync::RwLock<Option<Tokens>>, ... }` shared as `Arc<AuthSession>`; never `Clone` tokens into other structs.
- Keep tokens out of state that widgets rebuild on: refresh every few minutes would rebuild everything below scope for nothing. Authentication state holds the user ("Users, user info and sessions", architecture.md).
  Rust: Applies as-is (UI state = `User`; tokens in a separate service). Depends on toolkit.
- Auth middleware of the HTTP client gets callbacks, not the storage ("Callbacks instead of references", dependencies.md): ask for token, report a 401.
  Rust: Give the client closures/trait objects: `Arc<dyn TokenProvider>` with `async fn access_token()` and `async fn on_unauthorized(failed)`; implement as `reqwest_middleware::Middleware` (not verified) or a thin wrapper `ApiClient::send`.
- Refresh before token expires, not after first 401: a minute of margin. A 401 still triggers refresh (server may revoke early); refreshing ahead spares requests near expiry a failed first attempt and a second round trip.
  Rust: Applies as-is; margin `Duration::from_secs(60)`; read `exp` by base64url-decoding the payload (`base64` `URL_SAFE_NO_PAD`) plus `serde_json`, or `jsonwebtoken` 12.0.0 only for decoding header/claims with validation disabled (do NOT use it to "authorize" on the client).
- Only an access token, without refresh token, works when it lives long; then sign-out on another device or a ban takes effect only at expiry. Short access plus refresh gives both: requests checked without a DB, and sessions the server can end.
  Rust: Server-side design; applies as-is.
- Requests needing refresh at the same time share one: ten requests with an expired token start one refresh, not ten, and the refresh token is not spent ten times. Share the refresh future, not a lock around every request: serializing all requests makes each wait for the one before it.
  Rust: A `tokio::sync::Mutex<Option<Shared<BoxFuture<..>>>>` or, simpler, `futures::future::Shared` over the refresh future stored in the session (cleared on completion); or a `tokio::sync::OnceCell`-style single-flight (`async-singleflight`, not verified). Do not hold a `Mutex` across all requests.
- With refresh token rotation (server answers refresh with a new refresh token and invalidates the old), a spent refresh token sent again is taken as stolen: RFC 9700 (OAuth security best practice, 4.14.2) has server then revoke the active one, signing the user out. Two parallel refreshes do exactly that: one more reason for sharing one.
  Rust: Applies as-is.
- Rotation also orders the writes: new pair in memory and in the store before the request is retried (checked: `accessToken()` completes only after the store's `write`). A process killed before the write leaves a dead refresh token on device: user signs in again. Refresh on demand, before a request, as `AuthSession` does: no timer refreshes while the app is in the background.
  Rust: Applies as-is: `store.write(&tokens).await?` before returning the new access token; no background timer.
- A 401 for a token already replaced is retried with the new one, without a refresh. The token to compare is the one the failed request carried, read back from its `Authorization` header: by the time the response arrives memory may hold a newer one.
  Rust: Applies as-is: pass the token the request was built with into `on_unauthorized(failed_token)`.
- The refresh call and the retry do not go through the auth middleware again ("HTTP middleware", dependencies.md): a 401 for the refresh itself must not start another refresh.
  Rust: Use a separate bare `reqwest::Client` for refresh/revoke.
- Refresh rejected (401 or 403): sign out. Network error during refresh: keep the user signed in and fail the request.
  Rust: `Result<Option<Tokens>, NetError>`: `Ok(None)` = rejected (sign out), `Err(_)` = keep session.
- Sign-out forgets tokens in memory and tells the app at once, clears the store, and asks the server to revoke the refresh token without waiting. A sign-out that first awaits the server fails offline and leaves the user signed in; a revocation that never arrives costs less (token expires on server). A refresh still running when the user signs out is discarded, and the refresh token it brought back is revoked too, so it cannot sign the old session back in (checked).
  Rust: `tokio::spawn(async move { let _ = revoke(rt).await; })` fire-and-forget (log, do not propagate); compare an `Arc` identity or a session generation counter (`AtomicU64`) after the refresh to detect "signed out meanwhile" (the Dart code uses `identical(_tokens, current)`).
- At startup stored tokens are read with a timeout, since the store is a platform channel that can fail or hang: failure or no answer in time means signed out. Awaited before the first screen; anything calling the network is not ("Startup and creating dependencies", dependencies.md).
  Rust: `tokio::time::timeout(Duration::from_secs(3), store.read())`; `keyring` calls are blocking: wrap in `tokio::task::spawn_blocking`.
- When a vendor SDK owns sign-in (Firebase Auth, Supabase) it stores and refreshes tokens itself: do not store again and do not write a second refresh. Middleware asks the SDK per request: `await user.getIdToken()` returns cached token and refreshes only when expired; Supabase `auth.currentSession?.accessToken`.
  Rust: Applies as-is if a vendor SDK exists (Supabase/Firebase have no first-party Rust client verified here).
- Ending a session (sign-out on another device, ban, unpaid account) is the server's: deletes the refresh token, keeps the access token on a deny list for the rest of its life.
  Rust: Server-side; applies as-is.
- `auth_session.dart` (Examples) does all of this; `ApiClient$AuthenticationMiddleware` calls `accessToken()` for every request and `onUnauthorized(token)` on a 401, then retries once.
  Rust: Retry exactly once.

### What the server checks
A JWT is trusted only after the server has checked all of it:
- Signature, with the algorithm the server expects; never take the algorithm from the token's `alg` header (`none`, or HS256 keyed with an RSA public key = classic forgeries).
- The key by `kid` from the issuer's published key set (JWKS); keys rotate: cache the set, fetch again once when a `kid` is unknown.
- `exp` (and `nbf`) with small clock-skew allowance.
- `aud` and `iss`: token issued for this project by the expected issuer (a token signed by same provider for another project passes the signature check).
- Revocation where it matters: Firebase `verifyIdToken(token, checkRevoked: true)` makes an extra call; without it a revoked user's ID token is accepted until it expires (ID tokens live an hour).
- `verifyIdToken` checks signature, expiry, project (`aud`), issuer; a hand-written verifier must check all.
Rust: Server-side; if you write a Rust backend: `jsonwebtoken` 12.0.0 `Validation::new(Algorithm::RS256)` with explicit algorithms, `set_audience`, `set_issuer`, `leeway`, JWKS via `jsonwebtoken::jwk`. Not relevant to a Reddit reader client.

### Sign-in through a browser (OAuth)
- Provider's page opened in system browser or platform sign-in session (`ASWebAuthenticationSession` on Apple, Custom Tabs on Android) via provider SDK, `flutter_appauth`, or `flutter_web_auth_2`. Never in a `WebView`: app would see the password, and Google answers a sign-in from embedded web view (`WKWebView` included) with `disallowed_useragent`.
  Rust: Desktop: open default browser + local loopback listener. Android: Custom Tabs via JNI; iOS: ASWebAuthenticationSession via bindings (toolkit dependent). Web: normal redirect.
- Authorization code flow with PKCE (RFC 7636): app makes random `code_verifier`, sends its SHA-256 (`code_challenge`, method `S256`); returned code useless without verifier. RFC 9700 requires PKCE for apps and says not to use implicit flow (returns tokens in redirect URL). Checked: `supabase_flutter` 2.18 defaults to `AuthFlowType.pkce`.
  Rust: `oauth2::PkceCodeChallenge::new_random_sha256()` (oauth2 5.0.0, stale but functional) or hand-roll with `rand` 0.10.5 + `sha2` 0.11.3 + `base64` 0.23.1 (URL_SAFE_NO_PAD). `openidconnect` 4.1.0 for OIDC.
- Redirect is a deep link into the app: prefer `https` App Link/Universal Link to a custom scheme, which any app can register (Google no longer accepts custom schemes for Android clients). Desktop on macOS/Windows/Linux uses loopback redirect (`http://127.0.0.1:<port>`, RFC 8252), recommended by Google.
  Rust: Bind `tokio::net::TcpListener` / `std::net::TcpListener` on `127.0.0.1:0` (ephemeral port), serve one request, then close.
- The sign-in method has no result to return: opens browser and returns; session arrives later on the authentication stream when the redirect brings the user back. Controller goes `processing` -> `idle` when the browser opens, not `successful`, and takes the signed-in user from the stream, its single source. User may close the browser and never come back, so no spinner waits for the redirect.
  Rust: `tokio::sync::watch::Sender<AuthState>`; sign-in fn returns `()` after opening the browser.
- Pick one path for signed-in state: the stream. A password sign-in that returns the session while the stream also reports it updates the state twice for one event.
  Rust: Applies as-is: single source (`watch` channel).

### Expected errors
Fact: wrong password, taken email, weak password = server's answer, not a failure of the app. Data layer reads server's error code from `APIClientException`'s `data` and maps to app's exception (`RejectedException(code: 'invalid_credentials')`, "Errors" repositories.md); screen shows through `errorText` (localization.md); not reported. In controller nothing to catch: observer sees every error; `isExpectedFailure` keeps expected ones (every `ExpectedException`, `RejectedException` included) out of crash reporter, while `error:` sets the `error` state for all of them (controllers.md "Where the error goes").
Example controller: `signIn(email, password) => handle(() async { setState(AuthState.processing(user: state.user)); await _repository.signIn(email, password); }, error: (e, st) async => setState(AuthState.error(user: state.user, error: e)), done: () async => setState(AuthState.idle(user: state.user)));`
Example `isExpectedFailure(Object error) => switch (error) { ExpectedException() => true, APIClientException$Network() => true (no connection, a 5xx), APIClientException$Authorization() => true (middleware refreshes or signs out), TimeoutException() => true, SocketException() => true (dart:io, VM only; web build leaves this case out), _ => false }`.
- Every `ExpectedException` is expected (`error is ExpectedException`), a `RejectedException` with any code included: server said no and screen shows its text. A bug is not an `ExpectedException`: the data layer does not turn a code it cannot place into a rejection, it passes the client's own exception on, and that one is reported. A type the project does not own (a `PlatformException` with known code) is added as one more case in `isExpectedFailure`, never in a `catch`. The list of expected failures lives in the type hierarchy and this one function, not in a list of codes.
Rust: `#[derive(thiserror::Error)] enum ApiError { Rejected{code, message}, Network(..), Unauthorized, Timeout, Decode(..), Other(..) }` and a single `fn is_expected(e: &ApiError) -> bool { matches!(e, ApiError::Rejected{..} | ApiError::Network(_) | ApiError::Unauthorized | ApiError::Timeout) }`; unknown server code is passed on as `Other`/`Unknown{code}` not remapped to `Rejected`. Single decision point at the reporting boundary (`tracing` layer / sentry `before_send`). `?` replaces try/catch plumbing; map `reqwest::Error` via `#[from]`. NoSleep: Reddit 429/403/404/quarantined/private subreddit are expected failures to show to the user, parse failures are reported.

### Storing tokens
Refresh token is the session; goes where the platform protects it:
- **Android**: Keystore. `flutter_secure_storage` 10+ encrypts with AES-GCM under a Keystore key by default; 9 used AES-CBC; its `encryptedSharedPreferences` option (Jetpack Security, deprecated) is gone in 11. Upgrade from 9 through 10 (migrates stored data) before 11: a direct jump loses it. Plain `SharedPreferences` is an XML file Android Auto Backup copies to user's cloud and restores on another device unless excluded.
- **iOS**: Keychain, with an accessibility keeping it on this device. `flutter_secure_storage` defaults to `unlocked`, letting the item move to a new device through encrypted backup; set `IOSOptions(accessibility: KeychainAccessibility.first_unlock_this_device)` (also readable in background for refresh from a push). `UserDefaults` goes into every backup.
- **Web**: no safe place for JavaScript. Refresh token readable by the page is stolen by any XSS; only an `HttpOnly`, `Secure`, `SameSite` cookie set by the server is out of reach. Keep access token in memory only.
- Storage is a platform channel, slow, with history of bugs (lost items after major upgrade, failures under concurrent access): read once at startup (`AuthSession.restore`), write only on sign-in and refresh, put behind one `ITokenStore`, treat missing/unreadable as "signed out", never as crash. Nothing that cannot be recreated by signing in again is kept there alone.
Rust: `keyring` 4.2.0 behind `trait TokenStore { async read/write/clear }` (blocking calls in `spawn_blocking`). Desktop only (macOS Keychain, Windows Credential Manager, Linux Secret Service). Android: needs Keystore via JNI (the `keyring` crate's Android support not verified); iOS Keychain supported by `keyring` (verify). Web/WASM: no secure store; keep in memory, rely on server HttpOnly cookie. Non-secret preferences use a config file via `directories`/`dirs` (not verified) plus `serde`. Mark backup exclusion on Android (`android:allowBackup`/`dataExtractionRules`) at packaging time.

### Biometrics
Fact: `local_auth` returns `true`/`false`; a hooked app (Frida on rooted device) returns `true`. Use it to confirm a person is there, not to protect anything. To protect a secret the platform must refuse to release a key without biometric check:
- Android: Keystore key with `setUserAuthenticationRequired(true)` and `setInvalidatedByBiometricEnrollment(true)`, used via `BiometricPrompt` with a `CryptoObject`.
- iOS: Keychain item or Secure Enclave key with `biometryCurrentSet` access control, so a new fingerprint/face invalidates it.
- `flutter_secure_storage` 11 (`AndroidOptions.biometric()`), `biometric_storage`, `biometric_signature` wrap these; read what a package does per platform before relying.
- A PIN works the same way: attempts counted by the server or a reinstall resets them.
Rust: Platform FFI only (JNI to Android Keystore/BiometricPrompt, Security.framework for iOS/macOS); no verified cross-platform Rust crate; not needed for NoSleep. The principle (biometric gates a key, not a bool) applies as-is.

## Dependencies

Fact: every package runs with the app's rights; a malicious update (as `event-stream` on npm) reads what the app reads.
- `pubspec.lock` holds exact version and SHA-256 of every hosted package (since Dart 2.19). Commit for apps; packages do not.
  Rust: `Cargo.lock` (checksums per crate) committed for binaries/apps; libraries traditionally may omit, but committing is now acceptable.
- CI and release builds run `flutter pub get --enforce-lockfile`: fails when lockfile does not match `pubspec.yaml` or a downloaded archive does not match its hash, instead of updating.
  Rust: `cargo build --locked`, `cargo test --locked`, `cargo fetch --locked`; in CI `cargo install --locked`.
- With lockfile committed and enforced, `^` constraints change nothing until someone runs `pub upgrade` and commits; review that diff like code.
  Rust: Same with `cargo update` and reviewing `Cargo.lock` diff (`cargo update --dry-run`; Dependabot/Renovate for cargo).
- `pub get` reports known vulnerabilities from the GitHub Advisory Database; fix or record why in `ignored_advisories` in `pubspec.yaml`. Dependabot (`package-ecosystem: "pub"`) or `osv-scanner --lockfile=pubspec.lock` watch for new ones.
  Rust: `cargo-audit` 0.23.0 (RustSec DB; active) and/or `cargo-deny` 0.22.3 (`[advisories]` with `ignore = [{ id = "RUSTSEC-...", reason = "..." }]` is the `ignored_advisories` analogue); Dependabot `package-ecosystem: "cargo"`; `osv-scanner` supports `Cargo.lock`.
- Git and path dependencies have no hash: pin a git dependency to a commit (`ref:`), never a branch.
  Rust: `git = "...", rev = "<sha>"` (never `branch`); `cargo deny` `[sources]` `allow-git`/`unknown-git = "deny"`.
- Prefer verified publishers; read the code of any package touching credentials, network or storage before adding it (package-freshness.md).
  Rust: `cargo-vet` 0.10.5 (audits/imports, updated today; supply-chain attestations) for the credential/network/storage crates; `cargo-deny` `[bans]`/`[licenses]`; prefer crates from well-known maintainers (check crates.io owners; RustSec for unmaintained). Embed dep list with `cargo-auditable` 0.7.8 in release builds. `cargo-geiger` 0.14.0 (unsafe counting) and `cargo-machete` 0.10.1 (unused deps) optional.

## Examples: `auth_session.dart` (point of each part)
- `Tokens` (immutable: `access`, `refresh`), `ITokenStore` (`read`, `write`, `clear`), `_maxEpochSeconds = 8640000000000`.
  Rust: `struct Tokens { access: SecretString, refresh: SecretString }`; `trait TokenStore`.
- `jwtExpiry(String jwt)`: splits on `.`, needs exactly 3 parts, base64url-decodes the payload (with `normalize` adding padding), reads `exp` as `num` (integer or `1.7e9` double), accepts only `0 <= exp <= _maxEpochSeconds`, returns `DateTime` UTC or `null`; catches `FormatException`. JWT is signed not encrypted: use expiry only to refresh early; never decide permissions from claims.
  Rust: `base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(parts[1])`, `serde_json::from_slice::<Value>`, `as_f64()`, range-check, `chrono::DateTime::from_timestamp`; returns `Option`.
- `AuthSession`: fields `margin` (1 min), `readTimeout` (3 s), `_store`, `_refresh` (returns new `Tokens` or `null` if rejected; throws on network error; sent through a client WITHOUT the auth middleware), optional `_revoke` (nothing waits), `_onSignedOut`; state `_tokens`, `_refreshing`.
  - `isSignedIn`; `restore()` reads store with timeout, `TimeoutException` or any `Exception` means signed out;
  - `signIn(tokens)` sets memory then `_store.write`;
  - `signOut()` = `_end(revoke: true)`;
  - `accessToken()` returns null if no tokens, refreshes via `_refreshOnce()` when `clock.now().toUtc()` is not before `expiry - margin`, else the current access token (uses `clock.now()` for testability);
  - `onUnauthorized(failedToken)`: if memory holds a different token return it (already refreshed), else `_refreshOnce()`;
  - `_refreshOnce()` = `_refreshing ??= _refreshTokens().whenComplete(() => _refreshing = null)` (single flight);
  - `_refreshTokens()`: calls `_refresh(current.refresh)`; if `!identical(_tokens, current)` (signed out or another user meanwhile) revoke the new refresh token with `.ignore()` and return null; if rejected (`null`) `_end(revoke: false)`; else `signIn(tokens)` (store write BEFORE retry) and return;
  - `_end({revoke})`: capture refresh token, set `_tokens = null`, call `_onSignedOut()`, fire `_revoke(...).ignore()`, then `await _store.clear()`.
  Rust: Port as `struct AuthSession` with `Mutex<Inner{tokens, generation: u64}>`, `Shared` future (or `OnceCell`-like single-flight) for refresh; time via an injected `Clock` trait (or `tokio::time::Instant` plus `start_paused` in tests, see Testing); revocation via `tokio::spawn`.

---------------------------------------------------------------------------------------------------
# PART 3: testing.md
---------------------------------------------------------------------------------------------------

## Rules

1. Test what the user or caller sees. Replace dependencies of the class under test, never the class itself: stub per test with `mocktail` or in-memory fake where state across calls is needed.
   Rust: Applies as-is: traits for dependencies; test the real struct against fakes/mocks. `mockall` 0.15.0 (active, updated 2026-06) for generated mocks (`#[automock]` on a trait), or hand-written fakes behind traits (preferred for stateful ones).
2. Mock the interface a class depends on (`IAuthService`), never its implementations (`AuthRemoteService`); keep implementations `final`; do not loosen them to be mockable. (See What to mock.)
   Rust: Applies as-is: depend on `trait AuthService` (generic `T: AuthService` for static dispatch or `Arc<dyn AuthService>`); structs are not subclassable anyway. `#[cfg_attr(test, mockall::automock)]` on the trait.
3. Test-only code in `lib/` is marked `@visibleForTesting`. (See Test-only code.)
   Rust: `#[cfg(test)]` modules/items, `#[cfg(any(test, feature = "test-util"))]` for items shared with other crates' tests, `pub(crate)` visibility; unit tests live in `mod tests` in the same file and can see private items.
4. Integration tests use `package:integration_test`, run with `flutter test integration_test/`; on web only `flutter drive` runs them. (See Integration tests.)
   Rust: `tests/` directory (each file is its own crate, public API only) run by `cargo test`/`cargo nextest run`; UI-level end-to-end depends on toolkit (Open questions); browser tests via `wasm-bindgen-test`/`thirtyfour`/`fantoccini`/Playwright (not verified).
5. Code that cannot be tested is the problem, more than code without tests. (See Testability.)
   Rust: Applies as-is.
6. A test never waits for real time: no `sleep`, no `Future.delayed` to "let it finish". Time is faked: `fakeAsync` in a unit test, `tester.pump(duration)` in a widget test.
   Rust: `#[tokio::test(start_paused = true)]` (requires tokio feature `test-util`) or `tokio::time::pause()` + `tokio::time::advance(d).await`; auto-advances when all tasks are idle. Never `std::thread::sleep` in tests.
7. Code that reads the time uses `clock.now()` from `package:clock`, never `DateTime.now()`, so a test can move it.
   Rust: Inject a `trait Clock { fn now(&self) -> DateTime<Utc>; }` (real vs fixed/fake), or use `tokio::time::Instant` (which tokio's paused clock controls) for durations/expiry; wall-clock `SystemTime`/`Utc::now()` is NOT affected by `tokio::time::pause`. `mock_instant` 0.6.1 (active) is an option for `Instant`/`SystemTime` mocking.
8. Generated test data (random names, long texts for layout tests) comes from a seeded `Random(42)`, passed in: a failure happens again next run.
   Rust: `rand::rngs::StdRng::seed_from_u64(42)` or `rand_chacha::ChaCha8Rng::seed_from_u64(42)` (rand_chacha 0.10.0, active) passed in; `proptest` 1.12.0 persists failing seeds; `fake` 5.1.0 for fake data (active).
9. Every test leaves nothing running: controllers disposed, streams closed, no pending timers.
   Rust: RAII/Drop; abort spawned tasks in test teardown (`JoinHandle::abort`, `JoinSet` dropped); `#[tokio::test]` runtime shutdown drops tasks; check `tokio::time` pending via paused runtime.
10. A data provider is tested with a real `ApiClientHttp` over `MockClient` (`package:http/testing.dart`) so client's own error mapping runs; drift against `NativeDatabase.memory()`, closed after each test; `SharedPreferencesAsync` against `InMemorySharedPreferencesAsync`. (See Testing the data layer.)
    Rust: Real `reqwest` client pointed at a local mock server: `wiremock` 0.6.5 (STALE: last release 2025-08-24, ~16 months; not yanked; 120M downloads) or `httpmock` 0.9.0 (active, 2026-10) or `mockito` 1.7.2 (2026-02). Recommend `httpmock` (actively maintained) unless wiremock's matcher API is preferred; either way the real client's error mapping runs. DB: `rusqlite` 0.44.0 with `Connection::open_in_memory()` (or `sqlx` 0.9.1 `sqlite::memory:`); prefs/config: `tempfile` 3.27.0 `TempDir`.
11. Slow suite is split across machines: `flutter test --total-shards N --shard-index I` when files hold many tests, by test file otherwise. (See Sharding.)
    Rust: `cargo-nextest` 0.9.152: `cargo nextest run --partition count:1/3` (or `hash:1/3`); by-test partitioning is built in and handles the "shard with no tests" case.
12. A controller is tested by the sequence of its states (`toStream()`, `emitsInOrder`, `isA<...>().having(...)`), not with `bloc_test` (controllers.md).
    Rust: Collect emitted states from a `tokio::sync::watch`/`mpsc` receiver (`tokio_stream::wrappers`/`futures::StreamExt::collect`) and `assert_eq!(states, vec![Processing, Successful(..), Idle])`; `matches!` for partial matches. UI-state model depends on toolkit.

## Testability
Insight: the surest sign of bad code is not missing tests but that a test cannot be written for a component. Each trouble points at a SOLID principle:
- Test has to change whenever anything in the app changes -> component does too much (single responsibility): split.
- Adding to the component breaks existing tests, or merges keep conflicting -> changed by editing instead of extending (open/closed): add new members/implementations; deprecate old ("Changing shared code", architecture.md).
- Misbehaves with a fake/mock of its dependency -> relies on one implementation not the contract (Liskov): any implementation of the interface must work.
- Depends on a huge interface and uses a third -> interface too wide (interface segregation): split into small interfaces; one class can implement several.
- A dependency arrives some way other than the constructor (global, service locator, static instance) -> a mock cannot replace it (dependency inversion): take the interface in the constructor.
Rust: Applies as-is. Small traits, constructor/generic injection (`struct Repo<A: AuthService>` or `Arc<dyn AuthService>`), no `static` singletons (or `OnceLock` only for process-wide immutable data). Also helps compile times (mock trait objects).

## Mocks with mocktail

Fact: writing mocks by hand is where most testing time goes, and a hand-written "mini repository" ends up testing the mock instead of the code. Use `mocktail` (no code generation; a dev_dependency) and set conditions in the test:
- Example: `class MockProductsRepository extends Mock implements IProductsRepository {}`; `setUp(() => repository = MockProductsRepository())`; `when(() => repository.products(categoryId: any(named: 'categoryId'), query: any(named: 'query'), page: 1, pageSize: any(named: 'pageSize'))).thenAnswer((_) async => (<Product>[apple, pear], 2));` then drive controller (`addTearDown(controller.dispose)`, `controller.toStream()`), `controller.load()`, `expectLater(states, emitsInOrder([isA<Products$ProcessingState>(), isA<Products$SuccessfulState>().having((s) => s.products, 'products', [apple, pear]), isA<Products$IdleState>()]))`, `verify(() => repository.products(categoryId: null, query: '', page: 1, pageSize: 50)).called(1)`. Second test: `.thenThrow(StateError('offline'))` -> 'a failing page keeps the rows'.
  Rust: `mockall`: `#[automock] trait ProductsRepository { async fn products(&self, ...) -> ... }` (use with `async_trait` or native async fn in traits; check mockall 0.15 async support), `repo.expect_products().with(eq(None), eq(""), eq(1), always()).times(1).returning(|..| Ok((vec![apple, pear], 2)))`. Or a hand-written `FakeProductsRepository` with a `Mutex<Vec<Call>>` for state; prefer hand-written fakes for stateful behaviour. `mocktail` (Rust crate 0.3.2 exists, small, 1.3M downloads) is NOT the same as Dart mocktail; do not recommend.
- Give each test the data the code expects and the data it does not (empty, malformed, error), then check how it reacts.
  Rust: Applies as-is; `rstest` 0.29.1 / `test-case` 3.4.1 for parameterised cases.
- `when(...).thenAnswer((_) async => ...)` for a `Future`, `.thenThrow(...)` for a failure, `verify(...).called(n)` when the call itself is the behaviour.
  Rust: `.returning(...)` returning `Ok`/`Err`; `.times(n)`; `.checkpoint()`.
- `any()` with a type of your own needs `registerFallbackValue(...)` once in `setUpAll`.
  Rust: Flutter/mocktail-only; mockall needs no fallback values (`mockall::predicate::always()`/`function(..)`).
- An in-memory fake fits where state across calls is needed: a repository whose `watch()` stream emits after `save()`, or a widget test driving a whole screen.
  Rust: Hand-written fake with `tokio::sync::watch`/`broadcast` plus `Mutex<HashMap>`.
- Do not test the mock: when a test only proves a stub returns what it was told, delete it.
  Rust: Applies as-is.

### What to mock
Mock what the class under test receives, an interface. A repository taking an `IAuthService` for server and another for local store is tested with two mocks of `IAuthService`, not mocks of `AuthRemoteService` and `AuthLocalService`. Example setup: `MockAuthService remote, local; MockInternetConnection connection; AuthRepositoryImpl(remote:, local:, connection:)`.
- The interface is the contract; a mock of it is one more implementation; mock of an implementation drags that implementation's dependencies and details into a test not about them.
- Only thing that works with class modifiers: a `final`/`base` class cannot be implemented outside its library and a test is another library, so `implements AuthRemoteService` does not compile; `abstract interface class` can be implemented anywhere.
Rust: `struct AuthRepositoryImpl<R: AuthService, L: AuthService, C: Connectivity> { remote: R, local: L, connection: C }` constructed with `MockAuthService::new()` twice (mockall generates a mock per trait). No class modifiers problem in Rust.

### Fakes for wide interfaces
Fact: when a test needs a couple of members of a wide interface (dependency container, platform service), extend mocktail's `Fake` and override only those; every other member throws `UnimplementedError`, so a test touching something not set up fails loudly. Example `class FakeDependencies extends Fake implements Dependencies { FakeDependencies({required this.productsRepository}); @override final IProductsRepository productsRepository; }`. Without mocktail: `implements` the interface and override `noSuchMethod(Invocation) => super.noSuchMethod(invocation)`.
Rust: Hand-written fake struct implementing the trait with `unimplemented!()` / `todo!()` bodies for untouched methods (panics loudly); prefer splitting wide traits (interface segregation). `mockall` unmocked calls panic by default ("No matching expectation found").

### Test-only code
Fact: class/member in `lib/` existing for tests (base class for test containers, constructor taking a clock, reset method) is `@visibleForTesting` (`package:meta`, also in `flutter/foundation.dart`). Stays public; analyzer warns (`invalid_use_of_visible_for_testing_member`) when used outside its library and outside tests. Warning, not a wall: still compiles and ships, so keep anything sensitive out. Mark the type AND the constructor/member callers use (on a class, the analyzer reports uses of the type, not a plain constructor call).
Rust: `#[cfg(test)]` (compiled out of release: a real wall, unlike Dart), or a `testing`/`test-util` Cargo feature for items other crates' tests need (`#[cfg(feature = "test-util")]`). `pub(crate)` for crate-internal.

## Testing the data layer
Principle: a data provider is tested against what it talks to: the real thing in memory when there is an in-memory form, otherwise the app's own client over a fake transport.
Rust: same principle.

### HTTP
- Give the provider a real `ApiClientHttp` (`packages/api_client/`) over `MockClient` from `package:http/testing.dart`, which answers each request with an `http.Response` the test sets. `ApiClient` is an interface, to swap transport, not to fake the client in these tests: with `ApiClientHttp` the client's own mapping runs (a 402 with `{"code": ...}` becomes `APIClientException$Client` with that body in `data`; a 500 an `APIClientException$Network`), so the test checks against what the client really throws. A mocktail `Mock implements ApiClient` also works but each answer needs a whole `APIClientResponse` and each failure a guess of the client's exception.
- Cover per method: expected answer AND the request sent; an answer of the wrong shape (`FormatException`); each backend code the provider translates (typed exception or `RejectedException`); an unknown code (passed on unchanged). Checked: these tests pass against the example.
- Example (`PaymentsDataProviderRemote.pay(orderId:)`): helper `json(body, status)` builds `http.Response(jsonEncode(body), status, headers: {'content-type': 'application/json'})`; captures `sent` request; tests: 'a receipt' (checks `receipt.total`, `sent.url.path == '/payments'`, request body `{'order_id': 'o1'}`), wrong shape -> `throwsFormatException`, `insufficient_funds` (402) -> `InsufficientFundsException`, `order_closed` (409) -> `RejectedException` with message `'Closed.'`, unknown code -> `APIClientException$Client` with `data == {'code': 'nobody_knows'}`; `addTearDown(client.close)`.
Rust: `httpmock::MockServer::start_async()` (or `wiremock::MockServer`): `server.mock(|when, then| { when.method(POST).path("/payments").json_body(json!({"order_id":"o1"})); then.status(200).json_body(json!({...})); })`, build the REAL `reqwest::Client` with the mock server's `base_url()`, assert on `mock.assert()` (request sent) and on the typed `Err` variants (`matches!(err, ApiError::Rejected{ref code, ..} if code=="order_closed")`). For NoSleep: Reddit JSON fixtures (listing, comments tree, error responses 403/404/429, `""` for `replies`) stored under `tests/fixtures/*.json` and loaded with `include_str!`. wiremock 0.6.5 stale (see crate table); `httpmock` recommended.

### Drift
- Open DB on `NativeDatabase.memory()`: every test gets a fresh empty DB and no file. The database class takes its `QueryExecutor` via constructor for this (`AppDatabase.memory()`, dependencies.md). Create in `setUp`, close after test (`addTearDown(database.close)`).
- Closing is what "Every test leaves nothing running" asks; drift counts open instances and prints a warning ("created the database class ... multiple times") in debug builds (drift 2.35.3, `db_base.dart`); close the DB instead of setting `driftRuntimeOptions.dontWarnAboutMultipleDatabases`.
- Test repository's queries and its `watch()` streams against this DB; mock the repository, not the database, in controller tests.
Rust: `rusqlite` 0.44.0 `Connection::open_in_memory()` (sync; wrap in `spawn_blocking` for async) or `sqlx` 0.9.1 with `sqlite::memory:` (single-connection pool, `max_connections(1)` so the in-memory DB is shared) plus migrations run in the fixture; each test builds its own; Drop closes. For NoSleep (offline cache/read history/settings) a DB may not even be needed; `serde_json` file in a `tempfile::tempdir()` suffices. Controller tests mock the repository trait.

### shared_preferences
- `SharedPreferencesAsync` (and `SharedPreferencesWithCache`) talks to `SharedPreferencesAsyncPlatform.instance`. In a test set it to the in-memory store before creating preferences (`shared_preferences_platform_interface` in dev_dependencies): `SharedPreferencesAsyncPlatform.instance = InMemorySharedPreferencesAsync.withData(<String, Object>{'theme.mode': 'dark'});` or `.empty()`.
- A new store in every `setUp` keeps tests independent.
- `SharedPreferences.setMockInitialValues` fills the store of the legacy class only; `SharedPreferencesAsync` ignores it and its constructor throws `StateError: The SharedPreferencesAsyncPlatform instance must be set.` when unset. Checked with shared_preferences 2.5.6, with a test of `ThemeDataProviderLocal` (`preferences_entry.dart`) on the in-memory store.
Rust: Settings store behind `trait SettingsStore`; real impl = JSON/TOML file in the OS config dir; test impl = `tempfile::TempDir` (3.27.0) or an in-memory `HashMap` fake. Fresh store per test. Equivalent of the legacy-vs-async trap: keep one store type, no global.

## Widget test
Principle: test behaviour the user sees, not the widget tree layout.
Steps: 1) create `test/<feature>/<widget>_test.dart`; 2) replace services with in-memory fakes of repository interfaces (`IFooRepository`) and pass them to the real controller, do not mock the widget; 3) wrap in `MaterialApp` with `Localization.localizationsDelegates` and app theme so `Localization.of(context)` and theme extensions work; set test window size (`tester.view.physicalSize`) to the target screen size, reset in `addTearDown`; 4) `await tester.pumpWidget(...)`, interact `tester.tap`/`tester.enterText`, then `pump()` or `pumpAndSettle()`; 5) assert on visible text and state: `find.text`, `find.byType`, fake repository's calls; 6) cover empty, loading, error, filled states, and one failing action.
Rules: dispose controllers in `tearDown`, no timers/streams open; `tester.runAsync` for real I/O (assets, processes); a test of what rebuilds changes state as the app does (`setState`, a notifier) and calls `tester.pump()` (a second `pumpWidget` with the same `const` root built that root again, checked, so build counts after re-pumping say nothing); run `flutter test test/<feature>/`.
Rust: Flutter-only API; the PRINCIPLE (test via fakes behind traits, cover empty/loading/error/filled, one failing action, assert on visible output) applies as-is. Toolkit-dependent: egui -> `egui_kittest` (not verified); Dioxus/Leptos -> DOM tests via `wasm-bindgen-test`; Iced -> `iced_test` (not verified); Slint -> `i-slint-backend-testing` (not verified); GTK/Tauri -> webdriver. Separating a pure view-model (state enum + reducer functions) from rendering lets 90 percent be plain `#[test]`s regardless of toolkit (recommended). Screen sizes (phone/tablet/desktop breakpoints) become layout functions taking a width, unit-testable. See Open questions.

### Testing errors
Controllers and pipeline behind them:
- `ExpectedException` and `StateError` thrown in a controller both give `processing` -> `error` -> `idle` and one observer call. With real `ControllerObserver` and `ErrorUtil`, expected one is in the log, not in the queue; unexpected one is in the queue.
- An error caught by a typed `on` in the body reaches neither observer nor `error:`; a typed `on` with `rethrow` reaches both once.
- `runZonedGuarded`: a failed `unawaited` future reaches the handler, `.ignore()` does not.
- `ErrorHub`: an error before `configure` reaches the queue after it with its own time and its breadcrumbs; the limit is 100.
- `ErrorReporter`: a failing queue does not throw out of it; a call from inside the core is skipped.
- `redactSecrets`: per pattern a case that is cleaned and a look-alike that stays; a 5 MB line processed fast. A new kind of secret comes with both.
- Queue: identical errors merge by fingerprint, capacity 200, fingerprint does not change with numbers and UUIDs.
- Sender with a fake gateway: no connection spends no attempts; a partly accepted batch; three attempts delete the entry; a switched-off setting sends nothing; an entry from before consent never sends its data.
- `errorText` against the real HTTP client over `MockClient`: 503, 401, 403, 404, no connection, and a 4xx with a code.
Widgets with fake controllers/repositories:
- Failed save in a dialog: dialog stays open, `errorText` text at bottom, fields keep what was typed.
- `invalid_input` with a `field`: text under that field, not at bottom.
- Success: dialog closes with `true` and screen re-reads its list.
- On `processing`: Escape and the barrier do not close the dialog, buttons off.
- First load that failed: `LoadErrorView` shown, "Retry" calls `load`, no SnackBar. Re-read failed with data present: `RefreshFailedNotice` over old data.
- A cancelled confirmation does not call the controller's method.
Rust: Same test list is language-agnostic and applies as-is to the port's error pipeline (error enum -> `is_expected` -> log vs queue; fingerprint dedupe with numbers/UUIDs normalised via `regex`; consent filter; retry-3-then-delete with a fake gateway trait; redaction positive/negative plus a 5 MB perf test with a time bound). Rust specifics: panics instead of `StateError` (`std::panic::catch_unwind` in tests, `#[should_panic(expected = "...")]`); a failing unawaited task: `JoinHandle` result. Widget list (dialog states, retry view, refresh-failed notice) depends on toolkit.

## Integration tests
Fact: runs the real app on device/emulator/desktop/browser; written with widget-test API (`testWidgets`, `WidgetTester`, `find`) from SDK's `integration_test` (`integration_test: sdk: flutter` in dev_dependencies); lives in `integration_test/`. Example: `IntegrationTestWidgetsFlutterBinding.ensureInitialized(); testWidgets('signs in', ...)` runs `app.main()`, `pumpAndSettle`, enters email and password by `ValueKey('email')`/`ValueKey('password')`, taps text `'Sign in'`, expects `find.text('Home')`.
Two commands, same test file:
- `flutter test integration_test/ -d <device>`: Flutter's direction, same runner as unit/widget tests; Android, iOS, macOS, Windows, Linux; NOT web ("Web devices are not supported for integration tests yet.").
- `flutter drive --driver=test_driver/integration_test.dart --target=integration_test/<name>_test.dart`: older; host driver script talks to app; driver is two lines (`import 'package:integration_test/integration_test_driver.dart'; Future<void> main() => integrationDriver();`). Still needed for: web (start `chromedriver --port=4444`, then `-d chrome` or `-d web-server`, headless by default); screenshots saved on host (`binding.takeScreenshot(name)` plus `integrationDriver(onScreenshot: ...)` from `integration_test_driver_extended.dart`); performance numbers (`binding.traceAction(...)`/`binding.watchPerformance(...)`, run with `--profile`; driver `writeResponseData` writes to `build/`).
Needs besides widget API:
- **Finding things:** `find.byKey`, `find.text`, `find.bySemanticsIdentifier('sign-in')` for `Semantics(identifier: 'sign-in')`. Identifier is not shown/read to users; becomes `resource-id` on Android, `accessibilityIdentifier` on iOS, `flt-semantics-identifier` on web, so same id serves Flutter tests, Appium or XCUITest, and browser tests. Never put test ids into labels a screen reader reads.
- **System dialogs** (permission, notification prompt) are native: Dart cannot tap them. Grant before run (`adb shell pm grant <package> android.permission.CAMERA`, `xcrun simctl privacy booted grant camera <bundle id>`), drive with `patrol`, or keep permissions behind an interface most tests replace.
- **Screenshots** of a widget against a stored image: `matchesGoldenFile` in widget test (`alchemist` adds themes/platforms). To save images: whole app on Android/iOS `binding.takeScreenshot(name)` after `binding.convertFlutterSurfaceToImage()` once on Android (bytes reach your computer only through `flutter drive` and `onScreenshot`); whole app or one widget anywhere (Windows, macOS, Linux, web): wrap in `RepaintBoundary`, pump, `boundary.toImage(pixelRatio: ...)`, `image.toByteData(format: ImageByteFormat.png)`, `dispose()` the image (inside `tester.runAsync` in a widget test; holds only what Flutter draws: no platform views, no system bars); writing PNG with `File('screenshots/app.png')` works on desktop; on a phone the test runs on device where a relative path is not your project: send bytes back through `flutter drive`.
- **Coverage:** `flutter test --coverage` writes `coverage/lcov.info`.
- **An app that can be tested:** dependencies come from `main` and can be replaced so every test builds a fresh set; singletons/globals make tests share state and force one test per process (see Testability).
- Shader warm-up (`--cache-sksl`, `--write-sksl-on-exit`) gone from the Flutter tool: Impeller compiles shaders at build time.
- Do not write new tests with `package:flutter_driver` (`FlutterDriver`, `find.byValueKey` from a separate process): `integration_test` replaces it.
Rust: Toolkit-dependent. Cross-cutting equivalents: `tests/*.rs` for core crate end-to-end against a mock server (httpmock); `cargo nextest run`; web: `wasm-bindgen-test` + `wasm-pack test --headless --chrome`, or WebDriver (`fantoccini`/`thirtyfour`, not verified); stable test ids -> accessibility ids/`data-testid` in the toolkit; native permission dialogs: pre-grant with `adb shell pm grant ...`/`xcrun simctl privacy ...` (same commands, language-agnostic); golden/screenshot tests: `insta` 1.49.0 snapshots (text/binary) or toolkit-specific image diff; coverage: `cargo llvm-cov`. Dependency injection from `main` with fresh per-test state and no globals applies as-is. Shader warm-up note: not applicable.

## Sharding
Fact: `flutter test --total-shards N --shard-index I` runs one part so N CI jobs run in parallel; `I` is 0..N-1, outside is a usage error. Split is by test, not by file: checked with two shards the first and second test of one file ran on different shards, so every shard still loads/compiles every test file, and a shard with no test fails the job. Use the flags when files hold many tests each; else split by file ("Sharding tests", tooling.md).
Rust: `cargo nextest run --partition count:I/N` (1-based, e.g. `count:1/3`) or `hash:I/N` (deterministic by test name); partitions tests across jobs; empty partition does not fail. Separate compile per job is shared via `cargo nextest archive`/`--archive-file` (build once, run partitions on many machines). Use `cargo-nextest` 0.9.152 (active).

## Time in unit tests: fakeAsync
Fact: code with `Timer`, `Future.delayed`, debounce, throttle, periodic streams or timeouts is tested in a plain `test` inside `fakeAsync` (`package:fake_async`, dev dependency). Nothing waits: time moves only when the test moves it; a five-day timeout runs in microseconds.
Rust: `#[tokio::test(start_paused = true)]` + `tokio::time::advance(Duration)`/`sleep().await` (auto-advance). Needs tokio feature `test-util` (dev-dependency). Single-threaded runtime (`current_thread`, the default for `#[tokio::test]`).

### Moving time
- `async.elapse(duration)`: moves fake clock forward, fires every timer due within it, running microtasks before and after each; `async.elapse(Duration.zero)` lets pending futures finish without moving time past anything.
  Rust: `tokio::time::advance(d).await`; `tokio::task::yield_now().await` to let ready tasks run.
- `async.flushMicrotasks()`: runs scheduled microtasks without moving time; timers do not fire.
  Rust: `tokio::task::yield_now().await` (a few times) with the clock paused.
- `async.flushTimers()`: moves time until no timer is left, incl. timers fired ones schedule; periodic timer would run forever so throws after `timeout` (1 h fake default); `flushPeriodicTimers: false` stops when only periodic remain.
  Rust: With `start_paused`, awaiting anything auto-advances to the next timer when idle; there is no explicit flush-all (a periodic `interval` never ends: bound the test by `advance` or an explicit stop).
- `async.pendingTimers`: timers still scheduled; at end of test should be empty.
  Rust: No public API; assert by cancelling/joining the task (`handle.abort()`, `handle.await`).

### Futures
Fact: the `fakeAsync` callback is synchronous: never `await` inside it (nothing completes until time moves; test hangs). Register the expectation first, then move time. Example: `expectLater(queue.add(() {}), completes); expectLater(queue.close(), completes); async.elapse(Duration.zero); expect(queue.isClosed, isTrue); expect(() => queue.add(() {}), throwsStateError);`. `expectLater(future, completes)` (or `throwsStateError`, `completion(value)`) fails the test if the future has not done so by the end of `fakeAsync`.
- Quirk: a future belonging to the root zone does not move with fake time. `cancel()` on a subscription whose `StreamController` has no `onCancel` returns such an already-completed future whose callbacks wait for the real microtask queue (not run by `flushMicrotasks`/`elapse`). So code awaiting that `cancel()` stalls inside `fakeAsync`, and so does an `await for` loop left by error or `break`. Checked: a `then` on that future had not run after `flushMicrotasks` and `elapse`, ran at once when controller had an `async` `onCancel`. Test such code in a plain `async` test, or give the fake's controller `onCancel: () async {}`.
Rust: Flutter-only quirk (zone-based). In tokio you CAN `.await` inside a paused-time test (`#[tokio::test(start_paused = true)] async fn`), which is simpler; spawn the code under test, `advance`, then `join`/assert. Pitfall: `std::thread::sleep`/blocking I/O and `spawn_blocking` are not affected by paused time (real time); fake them behind a trait.

### Timers and debounce
Fact example: `Debouncer(Duration(milliseconds: 300), searches.add)`; call `debouncer('f')`, elapse 200 ms, `debouncer('fl')`, elapse 299 ms -> `searches` empty; elapse 1 ms -> `['fl']`; `async.pendingTimers` empty. Search runs 300 ms after the last keystroke (relevant to NoSleep subreddit search).
Rust: `#[tokio::test(start_paused = true)] async fn debounce() { let d = Debouncer::new(300ms, tx); d.call("f"); advance(200ms).await; d.call("fl"); advance(299ms).await; assert!(rx.try_recv().is_err()); advance(1ms).await; assert_eq!(rx.recv().await, Some("fl")); }`. Implement debouncer as a task with `tokio::time::sleep` + cancel via `tokio::select!`/`AbortHandle`.

### The clock
Fact: inside `fakeAsync`, `clock.now()` from `package:clock` follows the fake time, from `initialTime` (real time if not given); `DateTime.now()` does not: code under test must read `clock.now()`. Example: `Session(startedAt: clock.now())`; elapse 4 days -> not expired; 1 more day -> expired; `fakeAsync(..., initialTime: DateTime(2026, 1, 1))`. `clock` helpers: `clock.daysAgo(3)`, `clock.monthsFromNow(1)`, `clock.yearsFromNow(5)`; `async.getClock(initialTime)` gives a second clock starting at another time moving with the same fake time.
Rust: Wall-clock is NOT controlled by `tokio::time::pause` (only `tokio::time::Instant`/timers). Options: (a) store expiry as `tokio::time::Instant` (monotonic) and use `advance`; (b) inject `trait Clock` (and `FakeClock` with `Mutex<DateTime<Utc>>` advanced in tests next to `advance`); (c) `mock_instant` 0.6.1. For `AuthSession`-style `exp` (wall-clock JWT time) use (b).

### Rules
- `fakeAsync` is for `test`; `testWidgets` already runs on fake time: move with `tester.pump(duration)`, real async work inside `tester.runAsync`.
  Rust: Flutter-only split; Rust has one mechanism (paused tokio time).
- Real I/O (files, sockets, processes, `Isolate.run`) does not run on fake time: fake behind its repository interface instead of calling inside `fakeAsync`.
  Rust: Applies as-is: real sockets/files/`spawn_blocking` use real time; fake behind trait or use a local server with real (short) time.
- Add `fake_async` and `clock` via `flutter pub add` (package-freshness.md): `clock` to `dependencies` when code reads it, `fake_async` to `dev_dependencies`.
  Rust: `cargo add --dev tokio --features test-util,macros,rt`; always `cargo add` (picks latest) and check crates.io freshness (as done in this digest).

---------------------------------------------------------------------------------------------------
# PART 4: tooling.md
---------------------------------------------------------------------------------------------------

## Rules

1. Project commands are `Makefile` targets (`make help` lists): get, generate, format, analyze, test, run, builds, and `ci` (runs what CI runs). A target is a few lines calling `flutter`, `dart`, or a `tool/` script; longer = Dart script. New projects start with one. (See The Makefile.)
   Rust: `justfile` (just 1.59.0, active) or `Makefile` for short commands; longer logic in `cargo xtask` (a workspace crate `xtask` with alias `[alias] xtask = "run --package xtask --"` in `.cargo/config.toml`). `just` avoids the Makefile tab trap and is cross-platform (Windows works), `make` is not on Windows by default. Recommendation: `justfile` + `xtask` for logic.
2. A script with a condition, loop, parsing or arguments is a Dart file in `tool/` run with `dart run tool/<name>.dart`. Shell only for one or two linear commands. (See Scripts in Dart.)
   Rust: `cargo xtask <name>` (Rust, cross-platform, typed, testable). Shell only for one/two linear commands.
3. New projects come with `scripts/{analyze,format,generate,test}.bash` (few linear commands each, `bash scripts/<name>.bash`) and `tool/dart/rename_project.dart`. (See Scripts of a new project.)
   Rust: `justfile` recipes replace the bash files; a rename tool is replaced by `cargo generate` templates or just editing `Cargo.toml` `name`/`package.metadata`.
4. A script's logic is a function with a unit test; `main` only parses args, calls it, sets `exitCode`.
   Rust: `xtask/src/lib.rs` holds functions with `#[test]`s; `main.rs` parses (`clap`) and returns `ExitCode`.
5. Start processes with an argument list (`Process.run('flutter', ['test', path])`), never a command string for a shell.
   Rust: `std::process::Command::new("cargo").args(["test", path])` (never `sh -c` with interpolated strings).
6. End a script by setting `exitCode` and returning from `main`, not `exit()` (drops unwritten output). 0 success, 1 failure, 64 wrong command line. (See Exit codes.)
   Rust: `fn main() -> ExitCode { ... ExitCode::from(64) }`; avoid `std::process::exit` (skips destructors; stdout is line-buffered but BufWriter may lose output). `clap` exits with 2 on usage errors by default; override if 64 matters (`sysexits` convention).
7. Script with subcommands uses `CommandRunner<int>`, awaits `run`, turns `UsageException` into exit code 64. (See Subcommands.)
   Rust: `clap` 4.6.10 derive with `#[derive(Subcommand)]`; `Cli::try_parse()` to map errors to your exit code.
8. A repository with several packages is one pub workspace; one `pub get`, `dart run build_runner build --workspace`, `flutter analyze`, `flutter test <members>` at the root cover every member; no loop over packages. (See Pub workspaces.)
   Rust: Cargo workspace (`[workspace] members = ["crates/*"]`, `resolver = "2"`/`"3"`, `[workspace.dependencies]`, `[workspace.lints]`): `cargo build/test/clippy --workspace`. Built in; no Melos equivalent needed.
9. Every PR runs format check, `flutter analyze`, tests and a build; any failure blocks merge. (See The pipeline.)
   Rust: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run`, `cargo build --release` (per target).
10. CI gets dependencies with `flutter pub get --enforce-lockfile`; later commands take `--no-pub`. Cache pub cache keyed on `pubspec.lock`. (See Dependencies and caching.)
    Rust: `cargo fetch --locked`/`--locked` on all commands; cache with `Swatinem/rust-cache` (GitHub action; not a crate, not verified) or `actions/cache` keyed on `Cargo.lock`; `sccache` optional (not verified). Offline: `--offline` after fetch.
11. Format check `dart format --output=none --set-exit-if-changed .` after `pub get`, before codegen. No `flutter format`. (See Format and analyze.)
    Rust: `cargo fmt --all -- --check` (needs no `pub get`; `rustfmt.toml` for width, `max_width = 100`).
12. Shard tests by test file, not `flutter test --total-shards`, when files hold few tests. (See Sharding tests.)
    Rust: `cargo nextest run --partition count:I/N` splits by test (sufficient), build once with `nextest archive`.
13. Coverage has a floor at its current value that only goes up; a drop fails the build. (See Coverage.)
    Rust: `cargo llvm-cov nextest --fail-under-lines <floor>` (cargo-llvm-cov 0.9.4, active), or `cargo-tarpaulin` 0.38.1 `--fail-under`. Floor stored in repo (a `.coverage-floor` file or CI var). Floor semantics unchanged.
14. Tools CI runs come from `dev_dependencies` (`dart run <package>`) or activated with a pinned version. (See Tools in CI.)
    Rust: `cargo install --locked <tool> --version X.Y.Z` or `taiki-e/install-action` pinned (GitHub action; not verified) or `cargo binstall` (not verified); better: pin tools in a `rust-toolchain.toml` + documented versions in CI file; xtask deps are locked by `Cargo.lock`.

## The Makefile
- `make` runs `generate`, `format`, `analyze`, `test`; `make help` lists targets from the `## description` after each.
  Rust: `just` default recipe plus `just --list` (doc comments before recipes appear in the list).
- `make ci` is what the CI job runs: `flutter pub get --enforce-lockfile`, format check, code generation, `flutter analyze`, `flutter test --coverage`, in that order.
  Rust: `just ci` = `cargo fmt --check`, `cargo clippy --locked -D warnings`, `cargo nextest run --locked`, `cargo llvm-cov ...`, `cargo deny check`, `cargo audit`. (No codegen step unless `build.rs`.)
- `ENV` picks configuration: `config/$(ENV).json` passed with `--dart-define-from-file` when the file exists (`make run ENV=production`).
  Rust: Runtime config via env vars/`config/<env>.toml` read with `serde`+`toml`/`figment`/`config` crates (not verified); compile-time via Cargo features. Remember: whatever is compiled in is public (security Part).
- Release builds (`build-apk`, `build-appbundle`, `build-ipa`, `build-macos`, `build-windows`, `build-linux`) use `--obfuscate --split-debug-info=build/debug-info`; web uses `--source-maps` (no `--obfuscate`). Keep `build/debug-info` of every release.
  Rust: release builds with `[profile.release] strip/lto/codegen-units/panic`; keep unstripped artefacts (`.dSYM`, `.pdb`, `.debug`) per version. Targets: `cargo build --release --target <triple>`; Android via `cargo-ndk`/`cargo-apk`/`xbuild`/`cargo-mobile2`, iOS via Xcode project or `cargo-xcode`, web via Trunk/`wasm-pack`/`dx` (toolkit dependent; none verified).
- Recipes are indented with a tab, not spaces, or `make` stops with "missing separator".
  Rust: Makefile-only quirk; `just` accepts spaces or tabs consistently.
- Project-specific steps (upload symbols, deploy, generate icons) are their own targets; a step with logic is a `tool/` script that the target calls.
  Rust: `just` recipe calling `cargo xtask <step>`.
- `make` is not installed on Windows by default; targets only call `flutter` and `dart` so a Windows dev can run the same commands by hand or install `make`.
  Rust: `just` is a single binary on Windows; or keep recipes as plain cargo commands.

## Scripts of a new project
- `scripts/analyze.bash`: `flutter analyze --no-pub`. -> Rust: `cargo clippy`.
- `scripts/format.bash`: `dart format` over `lib/` and `test/`, skipping generated files (`*.*.dart`), line length from `analysis_options.yaml`. -> Rust: `cargo fmt` (generated code can be `#[rustfmt::skip]`/excluded via `rustfmt.toml` `ignore`, nightly-only option; generated files go to `OUT_DIR`, not the tree).
- `scripts/generate.bash`: `flutter pub get`, `flutter gen-l10n`, build_runner, then `dart format`. -> Rust: no codegen step (derive macros/`build.rs` run at build); l10n via `fluent`/`rust-i18n` loaded at build or runtime (toolkit dependent).
- `scripts/test.bash`: `flutter test --no-pub --coverage --file-reporter json:reports/tests.json`, extra args passed through (`bash scripts/test.bash test/home/`). -> Rust: `cargo nextest run` with `--message-format libtest-json` (experimental, `NEXTEST_EXPERIMENTAL_LIBTEST_JSON=1`) or JUnit output `[profile.ci.junit] path = "junit.xml"` in `.config/nextest.toml`; extra args pass through `just test *ARGS`.
- `tool/dart/rename_project.dart --name=shop_app --organization=com.company [--description="..."]` renames package, organization, description everywhere: imports, `pubspec.yaml`, Android application id and `namespace`, Kotlin source folder and `package` line, iOS/macOS bundle ids (`flutter create` writes camelCase, `com.company.shopApp`); reads current values from the project; sorts imports at the end; commit before running; checked: after rename to `shop_app`/`org.shop`, `flutter analyze` and `make ci` passed.
  Rust: One-off; rename the crate in `Cargo.toml`, `use` paths, app id in the Android/iOS packaging config. Not worth automating.
- A script that grows a loop or condition becomes a Dart file in `tool/`; `.bash` files stay one or two commands, the same the Makefile runs.
  Rust: same rule with `xtask`.

## Scripts in Dart
Rule: Bash is fine for glue (one command or a few in a row); as soon as a script branches, loops, parses output or takes arguments, write it in Dart:
- Runs the same on macOS, Linux, Windows. Shell tools differ: `sed -i 's/a/b/' file` works with GNU sed, fails with BSD sed of macOS (wants `sed -i '' ...`; checked: macOS prints "unterminated substitute pattern" and leaves the file as it was). Windows needs WSL/Git Bash to run `.sh`.
- Has types, analyzer, lints, tests; agent edits it like the rest of the code.
- Has `dart:io` for files/processes, `dart:convert` for JSON, packages from pub.dev.
Rust: Same reasoning: `cargo xtask` (Rust). Crates for xtask: `clap`, `anyhow`, `serde_json`, `walkdir`/`ignore` (not verified), `duct`/`xshell` (not verified) for processes.
Where things go:
- Scripts live in `tool/` (package-layout folder for a package's own tools); not part of the app; nothing in `lib/` imports it.
- Logic in `tool/src/<name>.dart` as plain functions; `tool/<name>.dart` holds only `main`. Tests import the logic by relative path (`import '../../tool/src/test_shards.dart';` from `test/tool/`) so `flutter test` runs them.
- Packages only scripts need (`args`) in `dev_dependencies`; in a workspace a `tool` member package with its own `pubspec.yaml` keeps them out of the app's dependencies.
- A package whose product is a CLI is laid out differently (Shipping a command-line tool).
Rust: `xtask/` workspace member crate (`publish = false`), `xtask/src/lib.rs` logic + `main.rs` entry; its dependencies (clap, anyhow) stay out of the app crate; run `cargo xtask`; tests via `cargo test -p xtask`.

### Arguments
Fact: parse with `package:args` (example parses `--total`, `--index` with `ArgParser`, catches `ArgParserException`, validates ranges `total >= 1`, `0 <= index < total` before work, prints shard info, passes `args.rest` (after `--`) to `flutter test`, `_usageError` prints message + usage and sets `exitCode = 64`).
- Read values with `args.option('name')` (`String?`), `args.flag('name')`, `args.multiOption('name')`; `args['name']` returns `dynamic` and passes unchecked into `int.parse`.
- Check required options yourself: `addOption(..., mandatory: true)` is checked by `parse` only for an option with a `callback`; otherwise `args.option('name')` throws `ArgumentError`, an uncaught error with exit 255 instead of a usage message (checked: `args` 2.7.0).
- Validate ranges before any work, print `parser.usage` with the error.
Rust: `clap` derive: `#[arg(long, value_parser = clap::value_parser!(u32).range(1..))] total: u32` and `#[arg(long)] index: u32`, validate `index < total` after parse; `required = true` is enforced by clap (no 255 trap); trailing args `#[arg(last = true)] rest: Vec<String>` (the `--` convention).

### Subcommands
Fact: several tasks (`dart run tool/project.dart shard ...`) use `CommandRunner<int>` (`package:args/command_runner.dart`), one `Command<int>` per task in `tool/src/project_tool.dart`. Example `ShardCommand` (`name => 'shard'`, `description`, `run()` reads `argResults!`, validates, `usageException(...)`), `runProjectTool(arguments)` builds `CommandRunner<int>('project', 'Tasks of this project.')`, `return await runner.run(arguments) ?? 0;` and catches `UsageException` -> `stderr.writeln(error); return 64;`. `tool/project.dart` is `exitCode = await runProjectTool(arguments)`.
- `run` returns the exit code; wrong value reported with `usageException(message)` (throws `UsageException` carrying the usage).
- `CommandRunner.run` throws `UsageException` for unknown command/option; without `try` (or `await`) it is an unhandled exception with a stack trace and exit 255 instead of usage + 64 (checked).
- `run` returns `null` for `--help`, `<command> --help`, `help <command>`: treat as 0.
- Checked with `args` 2.7.0: unknown command/option, missing and out-of-range options gave 64 with message and usage on `stderr`; three help forms gave 0.
Rust: `clap` `Subcommand` enum + `match cli.command`; `Cli::try_parse()` gives `clap::Error` (`err.exit()` prints and exits with 2 for errors, 0 for help; use `err.use_stderr()`/`err.print()` and map to `ExitCode::from(64)` if you want sysexits parity). Help exits 0 automatically.

### Running processes
- `Process.run(executable, args)` waits and returns exit code plus output strings; `Process.start` streams; `ProcessStartMode.inheritStdio` writes straight to the script's terminal.
  Rust: `Command::output()` / `Command::spawn()` + `.status()`; `Stdio::inherit()`.
- Pass arguments as a list: each element reaches the program as is (spaces, `;`, `$HOME` not interpreted; checked `Process.run('echo', ['a b; rm -rf x', r'$HOME'])` prints literally). A command string for `sh -c` is word-split and expanded and breaks on a file name with a space.
  Rust: `Command::arg`/`args` (no shell) has the same guarantee.
- Non-zero exit code is not an exception: check `result.exitCode`. A missing executable throws `ProcessException`.
  Rust: `status.success()`; missing executable = `io::Error` `NotFound` from `spawn`.
- On Windows `flutter` and `dart` from the SDK are batch files (`bin/flutter.bat`); pass `runInShell: Platform.isWindows`; dart:io docs warn a batch file may run through `cmd.exe` either way so arguments are parsed by shell rules: never pass untrusted text to a batch file. (Not run on Windows here.)
  Rust: `cargo`/`rustc` are real executables (no batch issue); but any `.bat`/`.cmd` spawned via `Command` on Windows has the same cmd.exe argument-injection caveat (Rust std hardened it: CVE-2024-24576 BatBadBut, fixed 1.77.2).
- Several processes at once interleave output: capture each with `Process.run` and print when it ends, or prefix lines with the job's name.
  Rust: `Command::output()` per task under `JoinSet`/threads; print after completion.
- CPU count: `Platform.numberOfProcessors`, not `nproc` or `sysctl`.
  Rust: `std::thread::available_parallelism()`.
- To find packages of a pub workspace use `dart pub workspace list` or read the root `pubspec.yaml` `workspace:` list. When walking directories skip `.dart_tool`, `build`, hidden folders by comparing path SEGMENTS, not substrings (a substring test for `pub-cache` also skips `my_pub-cache_tools`).
  Rust: `cargo metadata --format-version 1 --no-deps` (parse with `serde_json`/`cargo_metadata` crate, not verified); skip `target/` by path component equality (`Path::components()`), not `contains`.

### Exit codes
- `exit(code)` stops the VM at once: does not wait for async work or run `finally` blocks, so buffered output is lost (`dart:io` docs). Set `exitCode = code` and return from `main`.
  Rust: `main() -> ExitCode`; avoid `std::process::exit` (no destructors/flush of owned writers).
- 0 success, 1 a failure the script found (tests failed, coverage too low), 64 wrong command line (`dart` and `flutter` exit 64 on unknown option, checked).
  Rust: same convention (`ExitCode::SUCCESS`, `FAILURE`, `from(64)`).
- Keep codes 0..127: on Linux/macOS only low 8 bits survive (`-1` becomes 255); Dart exits 254 for a compile error and 255 for an uncaught exception.
  Rust: Same OS limits; a Rust panic exits 101; `ExitCode::from(u8)` enforces range.

### Shipping a command-line tool
- Entry points `bin/<name>.dart` with only `main`; runner, commands and logic in `lib/src/` for tests and other code. A CLI only some users of a library need is its own package (workspace member).
  Rust: `src/main.rs` thin; logic in `src/lib.rs`; or a separate `*-cli` crate in the workspace.
- `executables:` in `pubspec.yaml` names commands; install with `dart install <package>` (also `<package>@^1.0.0`, git/path descriptor) or `dart pub global activate <package>`.
  Rust: `[[bin]]` targets; `cargo install --locked <crate>`; `cargo-dist` 0.34.0 for release binaries/installers (active).
- `dart compile exe bin/<name>.dart -o <name>` builds self-contained exe for the host OS; only other target Linux (from macOS `--target-os=linux --target-arch=x64` gave x86-64 ELF; `windows`, `android`, `ios` refused; checked Dart 3.13). Build each other OS on its own CI runner. A Dart exe does not run on Android or iOS. A CLI using native code assets is built with `dart build cli`.
  Rust: `cargo build --release --target <triple>` plus `rustup target add`; cross-compilation to many targets works (`cargo-zigbuild`/`cross`, not verified); Android/iOS binaries via NDK/Xcode. Rust is strictly better here.
- The tool's code does not import Flutter: `dart compile exe` of a file importing `package:flutter/foundation.dart` failed ("Dart library 'dart:ui' is not available on this platform"); a dependency with build hooks (`shared_preferences` brings `objective_c`) stops with "'dart compile' does not support build hooks, use 'dart build' instead" (checked).
  Rust: Keep CLI/xtask crates free of the GUI crate (separate workspace members; `cargo build -p xtask`) so they compile fast and without native deps.

## Pub workspaces
Fact (Dart 3.6, Flutter 3.27+): a repository with several packages (app, `packages/*`, a `tool` package) is one workspace. Example root `pubspec.yaml` (`name: shop_workspace`, `publish_to: none`, `environment: sdk: ^3.11.0` (globs in `workspace:` need 3.11; without them `^3.6.0`), `workspace: [app, packages/*]`); members have `resolution: workspace`; a member depending on another by name and version (`shop_core: ^1.0.0`) needs no `path:`.
Rust: Cargo workspace: root `Cargo.toml` `[workspace] members = ["app", "crates/*", "xtask"]`, `resolver = "2"`/"3", members use `workspace = true` for shared `[workspace.dependencies]`, `[workspace.package]` (version, edition) and `[workspace.lints]`; path deps `shop_core = { path = "../crates/shop_core" }` (path IS needed in Cargo, with optional `version`). Globs supported natively. `cargo workspaces` 0.4.2 is only for publishing/versioning (updated 2025-12; OK).
Checked facts (Flutter 3.47/Dart 3.13):
- One `flutter pub get` resolves the whole workspace into the root `pubspec.lock` and `.dart_tool/package_config.json`; a member gets only `.dart_tool/pub/workspace_ref.json`; member depending on another by name+version uses that member (no `path:`, no `dependency_overrides`).
  Rust: One `Cargo.lock` at workspace root, one `target/` dir: same.
- Every pubspec needs SDK lower bound >= 3.5 (`^3.4.0` -> "`workspace` and `resolution` requires at least language version 3.5"); globs need 3.11; a folder matched without `pubspec.yaml` is skipped; a listed member without `resolution: workspace` fails resolution.
  Rust: `rust-version` (MSRV) in `[workspace.package]`; members need `edition`; Flutter-only constraints.
- One version of each package for all members: incompatible constraints fail the resolution for everyone; pure Dart member resolved with versions Flutter SDK pins through `flutter_test`; with Flutter 3.47.9 a member with `test` in `dev_dependencies` and `build_runner` 2.17.1 failed to resolve; with `flutter_test` instead of `test` it resolved; same in a single Flutter package: tests use `flutter_test`, not `package:test`.
  Rust: Cargo unifies semver-compatible versions and can keep multiple semver-incompatible versions side by side (no global conflict); Flutter-only issue. Feature unification is the Rust gotcha (a feature enabled by one member is on for all; `resolver = "2"` limits it per target/dev).
- `dependency_overrides` in a member applies to the whole workspace (`direct overridden` in lockfile): keep overrides in the root pubspec.
  Rust: `[patch.crates-io]`/`[replace]` only honoured in the workspace root manifest: same.
- Migrating: first `pub get` deletes each member's old `pubspec.lock` and `package_config.json`; delete them from git.
  Rust: Remove member `Cargo.lock` files when merging into a workspace.
- `--enforce-lockfile` covers the members: after a new dependency was added to a member `flutter pub get --enforce-lockfile` exited 65 at root and member. `dart pub get` resolves Flutter members when `dart` is the Flutter SDK's.
  Rust: `cargo build --locked` fails if `Cargo.lock` needs an update.

### Commands at the root
- Code generation: `dart run build_runner build --workspace -d` builds every member in one run, one compile of the builders (`-d` = `--delete-conflicting-outputs`); `--workspace` since build_runner 2.11, stable since 2.14; `dart run build_runner clean --workspace` clears cache; ran at root with `build_runner` only in members' `dev_dependencies` (checked). See generated-files.md.
  Rust: Not needed (no external generators; `build.rs` and proc macros run in `cargo build`).
- Analysis: `flutter analyze --no-pub` (or `dart analyze`) at the root analyzes every member, each with its own `analysis_options.yaml` (checked: an error set only in a member's file was reported from the root).
  Rust: `cargo clippy --workspace --all-targets --locked -- -D warnings`; per-member lints via `[lints] workspace = true` plus overrides in each `Cargo.toml`.
- Tests: since Flutter 3.32 `flutter test --no-pub --coverage app packages/shop_core` at the root runs both members in one run and writes one `coverage/lcov.info` at the root with root-relative paths (`SF:packages/shop_core/lib/shop_core.dart`). Pass members that have a `test/` folder (from `dart pub workspace list`); plain `flutter test` at a root without its own `test/` stops with 'Test directory "test" not found'. Working directory of every test is then the root, not the member: a test reading `File('test/data.txt')` passed in the member and failed from the root; such a test finds its files another way, or its package is tested on its own.
  Rust: `cargo nextest run --workspace`; `cargo test` sets the working dir to the PACKAGE root, so `include_str!`/`env!("CARGO_MANIFEST_DIR")` fixtures work from the workspace root too; use `Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data.txt")` to be robust.
- `flutter clean` cleans only the package it runs in.
  Rust: `cargo clean` cleans the shared `target/` (use `-p <pkg>` for one).
- A workspace's `Makefile` runs `generate`, `analyze`, `test` once at the root; only per-package commands (`flutter clean`, a build) need the member list.
  Rust: `just` recipes call `--workspace`; builds per binary `cargo build -p app`.

### Melos
Fact: a workspace of local packages needs no Melos (resolution, codegen, analysis, tests covered). Melos is for publishing several packages (versions and changelogs from conventional commits with `melos version`, then `melos publish`) and for running a command only in packages a change touched. When used (checked with melos 8.10.1):
- Dev dependency of the root, run with `dart run melos <command>` (see Tools in CI), not unpinned `dart pub global activate melos`.
- Since Melos 7 config is under `melos:` in the root `pubspec.yaml`; `melos.yaml` no longer read. Since Melos 8 a script has either `run:` (once, at root) or `exec:` (in every package: a command string or a map with `command:` and options); both together are an error.
- `--diff=<ref>` keeps only packages changed since `<ref>` (`dart run melos exec --diff=origin/main...HEAD -- flutter analyze --no-pub`). The ref must exist in the clone else Melos stops with "is not an existing commit, tag or range of commits" and exit 1. A shallow CI clone has no `origin/main`; on GitHub Actions check out with `fetch-depth: 0`.
Rust: Not needed for one app. For publishing multiple crates: `cargo-release` 1.1.7 (versions, changelog hooks, `cargo release`) or `cargo workspaces` 0.4.2; conventional-commit changelogs: `git-cliff` (not verified). "Only changed packages": `cargo-hack`/`cargo-nextest --changed`? not verified; simplest is `git diff --name-only origin/main...HEAD` + `cargo metadata` filtering in an xtask; same `fetch-depth: 0` requirement in GitHub Actions. `cargo-semver-checks` 0.52.0 for published libs.

## CI
### The pipeline
Fact: CI runs on clean runners: every job starts from a checkout, leaves nothing behind, each step gives the same result every time. Feedback within minutes; a pipeline taking half an hour slows every change. On every push to a PR:
1. **Prepare**: SDK, `flutter pub get --enforce-lockfile`, code generation.
2. **Format** and **analyze**, in parallel with tests.
3. **Test**: unit and widget tests, sharded when the job grows past 5 to 8 minutes. Golden and integration tests run as their own jobs (fail for other reasons; golden images compared on one fixed OS).
4. **Coverage**: merge shards' reports and compare with floor.
5. **Build**: compile the app for each platform it ships on; catches what analysis and tests do not see (Gradle, CocoaPods, native code, signing). iOS/macOS builds need a macOS runner. Build-time values: "Build-time values" (configuration.md).
- A new push cancels the run it replaces (`concurrency: cancel-in-progress` on GitHub Actions, `interruptible: true` on GitLab). Anything longer than a couple of commands is a script in `tool/` that the YAML only calls, so it runs the same on a laptop.
Rust: Same pipeline: prepare (`rustup` toolchain from `rust-toolchain.toml`, `cargo fetch --locked`), `cargo fmt --check` and `cargo clippy` in parallel with `cargo nextest run`, coverage via `cargo llvm-cov`, build matrix per target (`ubuntu`, `macos`, `windows`, `wasm32-unknown-unknown`, Android/iOS targets). Add `cargo deny check` and `cargo audit` jobs. Same `concurrency` block; logic in `cargo xtask`/`just`. Compile time is the dominant cost: cache `target/` (`Swatinem/rust-cache`, not verified) and use `nextest archive` to build once.

### The SDK on the runner
- Pin Flutter version: `subosito/flutter-action` with `flutter-version` or `flutter-version-file: pubspec.yaml` (needs an exact version under `environment: flutter:`), or a container image with a version tag, never `latest`.
- Use the smallest image a job needs: analysis/tests need only the Flutter SDK; an Android build needs the Android SDK too.
Rust: Pin the toolchain in `rust-toolchain.toml` (`channel = "1.xx.y"`, `components = ["rustfmt","clippy","llvm-tools-preview"]`, `targets = [...]`) and install via `dtolnay/rust-toolchain` or `rustup` (actions not verified); never `stable` floating for release builds. Android jobs need NDK; iOS/macOS jobs need macOS runners.

### Dependencies and caching
- Prepare runs `flutter pub get --enforce-lockfile`; `flutter analyze` and `flutter test` run a plain `pub get` themselves unless `--no-pub`: pass it, so the job resolves once with the enforced lockfile.
  Rust: `--locked` on every cargo command (and `--frozen`/`--offline` after `cargo fetch`).
- Cache the pub cache keyed on hash of `pubspec.lock` files with fallback to last cache of the branch; `subosito/flutter-action` does it with `pub-cache: true` (key `hashFiles('**/pubspec.lock')`). GitLab caches only paths inside the project: set `PUB_CACHE: "$CI_PROJECT_DIR/.pub-cache"` and cache `.pub-cache/`.
  Rust: cache `~/.cargo/registry`, `~/.cargo/git` and `target/` keyed on `hashFiles('**/Cargo.lock')` + toolchain (Swatinem/rust-cache does this; GitLab: `CARGO_HOME: $CI_PROJECT_DIR/.cargo` and cache it).
- A repo with several packages is a pub workspace: one `--enforce-lockfile` pub get at root resolves every member into one `pubspec.lock`.
  Rust: one `Cargo.lock`.
- Generated files are not committed (generated-files.md), so CI runs `dart run build_runner build --workspace --delete-conflicting-outputs` before analyzing/testing; on GitLab one prepare job can pass `.dart_tool/` and generated files to later jobs as short-lived artifacts; on GitHub Actions each job runs setup itself with the cache.
  Rust: No generated-source step; if a job needs compiled artefacts from another job use `cargo nextest archive` or upload `target/` selectively.

### Format and analyze
- `dart format --output=none --set-exit-if-changed .` writes nothing, exits 1 when a file is not formatted (checked). `flutter format` does not exist.
  Rust: `cargo fmt --all -- --check` exits 1 on diff.
- Run it after `pub get`, before code generation. The formatter takes the language version from `.dart_tool/package_config.json`: without it a package with `sdk: ^3.6.0` was formatted in the new tall style instead of its own (checked). Before generation the tree holds only committed files; `dart format .` skips hidden folders but formats `build/` and generated files when they exist (checked).
  Rust: Formatting uses `edition` from `Cargo.toml`; `cargo fmt` skips `target/`; no ordering concern.
- Line length is `formatter: page_width: 100` in `analysis_options.yaml`, read by editor and CI (checked), not `--line-length` in a CI script.
  Rust: `rustfmt.toml` `max_width = 100`.
- New projects start with a strict `analysis_options.yaml`: `flutter_lints` plus `strict-casts`, `strict-raw-types` and ~150 more lints, package imports enforced as errors (`always_use_package_imports`), generated code and platform folders excluded, `scripts/**` left out. Examples in `docs/rules/` are checked with the same file. A rule is turned off only for the whole project with a comment saying why; a single `// ignore:` names the lint and the reason.
  Rust: `[workspace.lints.rust]`/`[workspace.lints.clippy]` in the root `Cargo.toml` (e.g. `unsafe_code = "forbid"`, `missing_docs = "warn"`, `clippy::pedantic` selectively, `unwrap_used`, `expect_used` in lib code, `dbg_macro`, `todo`), `clippy.toml`; per-site `#[allow(clippy::x)] // reason` (or `#[expect(...)]`, stable since 1.81, which fails if it becomes unnecessary: closest to the "names the lint and the reason" rule; `reason = "..."` field is stable with `lint_reasons`... check MSRV).
- `directives_ordering` sorts imports by package name; a renamed package needs `dart fix --apply --code=directives_ordering`; new projects run it at creation, and `rename_project.dart` after renaming.
  Rust: `rustfmt` sorts `use` (`reorder_imports = true` default); `imports_granularity` is nightly-only.
- `flutter analyze --no-pub` fails on infos by default; pure Dart package uses `dart analyze --fatal-infos`. Fix what it reports; never turn lints off to get green. Deprecations: architecture.md.
  Rust: `cargo clippy ... -- -D warnings` (promote warnings to errors in CI only; local can warn); `RUSTFLAGS="-D warnings"` for builds also OK; `#[deprecated]` warnings follow the same rule.

### Sharding tests
Fact: `flutter test --total-shards N --shard-index I` (index from 0) splits tests inside each test file by position (checked in `test_core` 0.6.18). Consequences: every shard loads and compiles every test file (loading time not divided); a file with fewer tests than shards puts them all on low shards: with four files of one test each and two shards, shard 0 ran all four, shard 1 found none and exited 79, failing the job (checked). Native flags work for a package whose files hold many tests each. Otherwise split by file: list test files, SORT them (every shard job must compute the same split; `Directory.list` promises no order), deal round-robin, pass the shard's files to `flutter test`. Dealing in turn keeps shard sizes within one file of each other; cutting into chunks of `ceil(n / N)` leaves shards empty (4 files in 3 shards: 2, 2, 0). In a workspace `flutter test` at root takes member folders and test files of any member: deal the `member/test/x_test.dart` paths of all members the same way. GitHub Actions: shard is a `matrix` value (`shard: [0, 1, 2]`); GitLab `parallel: 3` sets `CI_NODE_INDEX` from 1, so subtract one.
Rust: `cargo nextest run --partition count:{shard+1}/{N}` (1-based; GitHub `matrix: shard: [1,2,3]`) distributes individual tests deterministically and compiles once if you use `nextest archive`. No custom sharding script is needed (the whole `test_shards.dart`/`ShardCommand` becomes a CI flag).

### Coverage
- `flutter test --coverage` writes `coverage/lcov.info`. A library no test imports is not in it at all and does not lower the percentage (checked); a test that imports every file of `lib/` puts them in with lines at 0.
  Rust: `cargo llvm-cov` instruments all workspace crates linked into test binaries; crates/files never compiled into any test binary are absent (similar trap); use `--workspace`.
- Leave generated code out (`*.g.dart`, `*.freezed.dart`, `generated/`).
  Rust: `--ignore-filename-regex` (llvm-cov) for generated code/`build.rs` outputs/`xtask`.
- With shards, merge the reports file by file before computing the percentage: a file tested by two shards appears in both; adding `LF`/`LH` totals counts it twice.
  Rust: `cargo llvm-cov nextest --no-report` per shard then `cargo llvm-cov report --lcov` on merged `.profraw` (`llvm-cov` merges profile data), or merge lcov files (`lcov` crate 0.8.2 parses lcov; `grcov` 0.10.9 also merges). If you do not shard, no merge problem.
- In a workspace one run at root writes paths relative to root; a run inside a package writes package-relative paths: prefix them before merging separate per-package runs.
  Rust: `cargo llvm-cov --workspace` gives absolute paths by default; use `--remap-path-prefix` for stable reports.
- Floor is the current value stored in the repo (`--min` argument in workflow), raised when coverage rises, never lowered to merge a change; a fixed target such as 80% says nothing: coverage shows which lines ran, not what was checked.
  Rust: `cargo llvm-cov --fail-under-lines <floor>` (also `--fail-under-functions`, `--fail-under-regions`); floor stored in repo. Prefer `cargo llvm-cov` (0.9.4) over `cargo-tarpaulin` (0.38.1; also active, ptrace/LLVM engines; Linux-first).
- `tool/check_coverage.dart` reads shard files, calls `lineCoverage`, prints percentage, sets `exitCode = 1` below `--min`; needs no `lcov` or `bc` on the runner; works on Windows.
  Rust: Replaced by `--fail-under-lines`; a custom xtask only if merging sharded lcov by hand.

### Tools in CI
Fact: a tool fetched in the pipeline runs with the CI's secrets.
- Prefer a dev dependency run with `dart run <package>`: its version and hash are in the lockfile that `--enforce-lockfile` checks.
  Rust: Tools needing no install: `xtask` (locked by `Cargo.lock`). For `cargo-*` tools, `cargo install --locked <tool> --version <exact>` (installs from crates.io with its own locked deps).
- A global tool is activated with a version: `dart pub global activate cobertura 1.0.5`, never without one.
  Rust: Always `--version X.Y.Z` (and `--locked`); pin in `justfile`/workflow `env`.
- Pin third-party CI actions to a version (`@v2`), or to a commit SHA for actions that see secrets.
  Rust: Same for GitHub Actions (`Swatinem/rust-cache`, `taiki-e/install-action`, `EmbarkStudios/cargo-deny-action`: not verified).

### Example workflow
`.github/workflows/ci.yaml` for one package on GitHub Actions (action versions are examples: look up current): `on: pull_request, push: main`; `concurrency: group: ci-${{ github.ref }}, cancel-in-progress: true`; job `check` (checkout `@v7`, `subosito/flutter-action@v2` with `flutter-version-file: pubspec.yaml`, `cache: true`, `pub-cache: true`, then `flutter pub get --enforce-lockfile`, `dart format --output=none --set-exit-if-changed .`, `dart run build_runner build --workspace --delete-conflicting-outputs`, `flutter analyze --no-pub`); job `test` (`strategy: fail-fast: false`, `matrix: shard: [0, 1, 2]`; same setup; `dart run tool/test_shard.dart --total 3 --index ${{ matrix.shard }} -- --coverage`; `actions/upload-artifact@v7` name `lcov-${{ matrix.shard }}` path `coverage/lcov.info`). A `coverage` job (`needs: test`) downloads `lcov-*` and runs `dart run tool/check_coverage.dart --min <floor> lcov-*/lcov.info`; a `build` job runs `flutter build <platform>` on the runner that platform needs. Checked with `actionlint`.
Rust: Equivalent jobs: `check` (fmt, clippy `-D warnings`, `cargo deny check`, `cargo audit`), `test` (matrix `shard: [1,2,3]` running `cargo nextest run --partition count:${{ matrix.shard }}/3 --locked`), `coverage` (`cargo llvm-cov nextest --fail-under-lines N`), `build` matrix per OS/target. Keep `concurrency: cancel-in-progress`, `fail-fast: false`, pinned actions, `actionlint` for workflow lint.

## Examples
- `test_shards.dart` (`tool/src/test_shards.dart`): `findTestFiles(Directory)` lists `*_test.dart` recursively and SORTS (every shard job must agree; `Directory.list` promises no order); `splitIntoShards(files, total)` deals round-robin (shard i gets files i, i+total, ...), throws `ArgumentError.value` if `total < 1`, shard sizes differ by at most one so no shard empty while files >= shards; `runShard(files, arguments, workingDirectory)` returns 0 for an empty shard without starting anything (since `flutter test` with no paths runs EVERYTHING), else `Process.start('flutter', ['test', '--no-pub', ...arguments, ...files], runInShell: Platform.isWindows, mode: ProcessStartMode.inheritStdio)` and returns its exit code. Its test checked: every file lands in exactly one shard, no shard empty with at least as many files as shards, an empty shard starts nothing, `runShard` returns the exit code of a failing file.
  Rust: Not needed with nextest `--partition`. If hand-rolled: sort paths, `files.iter().skip(i).step_by(n)`; empty shard returns success without invoking the runner (same trap: `cargo test` with no filter runs everything).
- `line_coverage.dart` (`tool/src/line_coverage.dart`): `isGenerated(path)` (normalises `\` to `/`, true for `.g.dart`, `.freezed.dart`, `/generated/`); `lineCoverage(reports, include)` parses lcov (`SF:`, `DA:<line>,<hits>[,<checksum>]`, `end_of_record`), merges a file across reports line by line (line hit if any shard hit it, hits summed), returns `({int hit, int found})`. Its test checked merge of one file across two shards, generated files left out, Windows line endings and paths.
  Rust: Replaced by `cargo llvm-cov` merging; if needed, parse with the `lcov` crate 0.8.2 (reader + merging), same line-wise merge semantics.

---------------------------------------------------------------------------------------------------
# Crate / tool verification (crates.io, queried 2026-12-11)
---------------------------------------------------------------------------------------------------
Columns: max_stable_version | updated_at | total downloads. Flags: STALE = no update in over 12 months. No recommended crate had its latest stable yanked.

| Crate / tool | Version | Updated | Downloads | Use |
| --- | --- | --- | --- | --- |
| thiserror | 2.0.21 | 2026-09-23 | 2.09B | typed errors |
| anyhow | 1.0.105 | 2026-11-23 | 1.30B | app-level errors |
| serde / serde_json | 1.0.230 / 1.0.157 | 2026-12-08 / 12-07 | 1.9B / 1.8B | JSON models |
| tokio | 1.54.1 | 2026-10-21 | 1.33B | async runtime, `test-util` paused time, `JoinSet`, `OnceCell`, `watch` |
| futures | 0.3.34 | 2026-11-02 | 1.03B | `join!`, `Shared`, streams |
| mockall | 0.15.0 | 2026-06-28 | 206M | trait mocks |
| httpmock | 0.9.0 | 2026-10-20 | 36M | HTTP test server (recommended) |
| wiremock | 0.6.5 | 2025-08-24 | 120M | HTTP test server. STALE (about 16 months), not yanked, still widely used |
| mockito | 1.7.2 | 2026-02-02 | 67M | HTTP mock (alternative) |
| rusqlite | 0.44.0 | 2026-12-10 | 186M | SQLite (in-memory tests) |
| sqlx | 0.9.1 | 2026-11-18 | 215M | async SQL alt |
| tempfile | 3.27.0 | 2026-03-11 | 1.11B | temp dirs/files in tests |
| keyring | 4.2.0 | 2026-08-29 | 48M | secure token storage (desktop OS keystores) |
| oauth2 | 5.0.0 | 2025-01-21 | 72M | OAuth2/PKCE. STALE (about 23 months), not yanked |
| openidconnect | 4.1.0 | 2026-10-31 | 20M | OIDC/OAuth, maintained alternative |
| cargo-audit | 0.23.0 | 2026-11-10 | 16.7M | RustSec advisories |
| rustsec | 0.34.1 | 2026-11-10 | 17M | advisory DB lib |
| cargo-deny | 0.22.3 | 2026-12-03 | 8.7M | advisories, licenses, bans, sources |
| cargo-vet | 0.10.5 | 2026-12-11 | 0.8M | supply-chain audits |
| cargo-auditable | 0.7.8 | 2026-11-25 | 1.75M | embed dep list in binary |
| cargo-nextest | 0.9.152 | 2026-11-13 | 14.6M | test runner, partitions, JUnit |
| cargo-llvm-cov | 0.9.4 | 2026-12-06 | 10M | coverage, `--fail-under-lines` |
| cargo-tarpaulin | 0.38.1 | 2026-12-07 | 3.3M | coverage alt |
| grcov | 0.10.9 | 2026-11-24 | 2.8M | lcov merge alt |
| lcov (crate) | 0.8.2 | 2026-03-22 | 2.9M | parse/merge lcov |
| just | 1.59.0 | 2026-10-15 | 3.2M | command runner |
| clap | 4.6.10 | 2026-11-24 | 1.46B | CLI parsing |
| cargo-release | 1.1.7 | 2026-10-21 | 0.56M | multi-crate publishing |
| cargo-workspaces | 0.4.2 | 2025-12-03 | 0.34M | workspace versioning (about 12 months old, borderline) |
| cargo-dist | 0.34.0 | 2026-11-02 | 0.2M | release binaries/installers |
| cargo-semver-checks | 0.52.0 | 2026-12-02 | 0.8M | semver lints for libs |
| cargo-machete / cargo-udeps / cargo-geiger / cargo-hack / cargo-about | 0.10.1 / 0.1.61 / 0.14.0 / 0.6.48 / 0.9.3 | 2026 | n/a | optional hygiene |
| unicode-segmentation | 1.14.0 | 2026-12-08 | 767M | graphemes |
| regex | 1.13.2 | 2026-11-19 | 1.54B | redaction (linear time) |
| secrecy | 0.10.3 | 2024-10-09 | 230M | secret wrapper. STALE (about 26 months), not yanked, API stable; fallback: own newtype + `zeroize` 1.9.2 |
| zeroize | 1.9.2 | 2026-11-17 | 1.0B | wipe secrets |
| url | 2.5.9 | 2026-11-20 | 1.19B | URL allow-listing |
| base64 / sha2 / rand / rand_chacha | 0.23.1 / 0.11.3 / 0.10.5 / 0.10.0 | 2026 | n/a | PKCE, seeded test data |
| jsonwebtoken | 12.0.0 | 2026-11-13 | 276M | decode/validate JWT (server side) |
| reqwest / rustls | 0.13.5 / 0.23.48 | 2026-09-08 / 12-03 | 1.0B / 1.2B | HTTP client, TLS (`https_only`) |
| ureq | 3.6.0 | 2026-12-05 | 307M | blocking HTTP alt |
| sentry | 0.49.6 | 2026-11-16 | 74M | crash reporting |
| tracing / tracing-subscriber | 0.1.44 / 0.3.23 | 2025-12-18 / 2026-03-13 | 1.18B / 834M | logging (tracing-subscriber 0.3.21 is yanked; use 0.3.23) |
| arc-swap | 1.9.5 | 2026-11-09 | 465M | lock-free token read |
| tokio-test | 0.4.6 | 2026-09-25 | 118M | test helpers |
| mock_instant | 0.6.1 | 2026-06-08 | 21M | mock Instant/SystemTime |
| chrono / time / jiff | 0.4.46 / 0.3.55 / 1.1.1 | 2026 | n/a | dates |
| proptest / insta / rstest / test-case / fake / serial_test / assert_cmd | 1.12.0 / 1.49.0 / 0.29.1 / 3.4.1 / 5.1.0 / 4.0.1 / 2.2.2 | 2026 | n/a | test tooling |
| strum | 0.28.0 | 2026-02-22 | 856M | enum string helpers |
| pretty_assertions | 1.4.1 | 2024-09-15 | 256M | STALE (about 27 months), not needed |
| mocktail (Rust crate) | 0.3.2 | 2026-04-16 | 1.3M | NOT the Dart mocktail; do not recommend |
| faux | 0.1.13 | 2025-09-27 | 2M | struct mocking, niche; skip |

Not verified on crates.io (named in text only as "not verified"; check before use): `bitflags`, `serde_path_to_error`, `serde_stacker`, `reqwest-middleware`, `async-singleflight`, `rustls-platform-verifier`, `rustls-native-certs`, `open`, `pulldown-cmark`, `ammonia`, `dotenvy`, `directories`/`dirs`, `fluent`/`rust-i18n`, `figment`/`config`/`toml`, `walkdir`/`ignore`, `duct`/`xshell`, `cargo_metadata`, `cargo-zigbuild`/`cross`, `cargo-binstall`, `git-cliff`, `fantoccini`/`thirtyfour`, `egui_kittest`, `iced_test`, `i-slint-backend-testing`, GitHub actions (`Swatinem/rust-cache`, `taiki-e/install-action`, `dtolnay/rust-toolchain`, `EmbarkStudios/cargo-deny-action`), `sccache`.

---------------------------------------------------------------------------------------------------
## Open questions / gaps
---------------------------------------------------------------------------------------------------
1. GUI toolkit undecided: widget-test equivalents (egui_kittest / iced_test / Slint testing backend / DOM tests), reactive state selectors ("rebuild on one part of a notifier"), responsive phone/tablet/desktop layout testing, localization wiring, the `switch`-in-widget-tree style, and `defaultTargetPlatform`-style UI platform branching all depend on it. Recommendation: keep a toolkit-free view-model crate (state enum + pure reducer functions + layout functions taking a width) so most tests are plain `#[test]`.
2. Android/iOS/web targets: `keyring` desktop-only confidence; Android Keystore/iOS Keychain/web storage unresolved. NoSleep likely needs no stored secrets at all (public Reddit JSON), so this may be moot unless Reddit OAuth login is added.
3. GitHub-issue bug-report form: if the Flutter app embeds a GitHub token, that is a leak (security rules "Secrets"); Rust port should open a prefilled `issues/new?title=&body=` URL or call a small proxy. Needs a check of what the existing app does (outside these four files). Body text typed by user must not be put in a URL beyond what the user submits, and logs/crash reports must not include it.
4. Comment-tree depth: `serde_json` recursion limit 128 and stack-overflow-aborts in Rust vs Dart's StackOverflowError; needs an iterative/flattening parse strategy (serde_stacker or a custom Visitor; unverified).
5. Cross-references to rule files NOT in my set (not digested here): repositories.md (Errors, Decoding response bodies, preferences_entry), controllers.md (Testing a controller, Reporting an error, Where the error goes), dependencies.md (HTTP middleware, Startup, Callbacks instead of references), architecture.md, widgets.md, localization.md, generated-files.md, configuration.md, package-freshness.md. Examples `ErrorUtil`/`ErrorHub`/`redact.dart` pipeline details live partly there.
6. Obfuscation/symbols for Rust: no equivalent of `--obfuscate`; decide strip vs symbolication policy (and Sentry symbol upload) once crash reporting is decided (is crash reporting even wanted in a reader app? consent-gated per the rules).
7. Mobile/web build tooling for Rust (cargo-ndk/xbuild/cargo-mobile2/Trunk/dx) was not verified and is toolkit-dependent; CI build matrix and signing (Play App Signing, `.p8`/`.mobileprovision` handling) depend on chosen targets.
8. Biometrics, RASP/Play Integrity/App Attest, certificate pinning: no verified Rust crates; judged out of scope for NoSleep.
9. Clock strategy: choose one (injected `Clock` trait vs `tokio::time::Instant`) early; wall-clock time is not controlled by tokio's paused time.
10. `oauth2`, `wiremock` and `secrecy` are STALE by the 12-month rule; alternatives noted (`openidconnect`/hand-rolled PKCE, `httpmock`, own newtype + `zeroize`). Reddit's own OAuth requirements (installed-app grant, PKCE support) were not checked here.
11. `Rust: Flutter-only, no Rust equivalent` items: class-modifier `@protected/@visibleForOverriding` hooks, `FutureOr`, zones, `$` naming, `const` collection mutation, `List.from` casts, `fakeAsync` root-zone quirk, `flutter_driver`, shader warm-up, widget-test `MaterialApp` wrapping.
