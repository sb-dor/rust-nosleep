# Digest C: architecture.md + repositories.md + dependencies.md (user's Flutter rules -> Rust port of NoSleep)

Sources (read completely): `.../fagent-src/assets/knowledge/rules/{architecture,repositories,dependencies}.md`.
Dart rule text is summarised as DATA. Identifiers are quoted exactly. Every item has a `Rust:` line.
Crate facts were checked against crates.io on 2026-12-11 (see "Crate verification table" at the end).

Conventions used in the Rust lines:
- "interface" = trait; `IFooRepository` -> `trait FooRepository`, `FooRepositoryImpl` -> `struct FooRepositoryImpl`; injected as `Arc<dyn FooRepository>` (needs `async-trait` or boxed futures for `dyn` async methods).
- Dart `Future` = `async fn` / `impl Future`; Dart `Stream` = `futures::Stream`.
- "UI crate" = the GUI crate, whose toolkit is undecided.

---------------------------------------------------------------------------------------------------

# PART 1: architecture.md

## Rules (top-of-file list)

1. **Layout.** An app has NO `lib/src/`: `lib/main.dart` entry, `lib/_core/` = code shared by features, each feature = a folder directly in `lib/` (`lib/authentication/`), no `feature/` wrapper folder. A package (also those in `packages/`) keeps Dart package layout: `lib/<package>.dart` exports the public API, code in `lib/src/`. Monorepo: every member of `apps/` laid out as an app, every member of `packages/` as a package. A project with another existing layout (`lib/src/`, `common/`, `feature/`) keeps it.
   Rust: Cargo workspace. App = binary crate (`src/main.rs`, `src/_core`-equivalent module, one `mod` per feature); package = library crate (`src/lib.rs` re-exports public API with `pub use`, rest private modules; `pub(crate)` replaces "other packages import only lib/x.dart"). See "Proposed Rust project layout".
2. **One state-management package per project**, chosen at creation: `control` (rule `docs/rules/controllers.md`) or `bloc` (`docs/rules/bloc.md`). Only that rule file is in `docs/rules/`. In a bloc project read "bloc" for "controller", `bloc/` for `controller/`. Never mix, never add a third.
   Rust: Flutter-only choice, but the principle applies: pick ONE state pattern (a `Controller` struct holding a `tokio::sync::watch` of a state enum, or the GUI toolkit's native model) and never mix. Depends on GUI toolkit (open question).
3. **Feature folders:** `models/`, `data/` (repository), `controller/` (`bloc/` in bloc projects), `widgets/`. Files named `<feature>_<role>.dart`.
   Rust: per feature a module (or crate) with submodules `models`, `data`, `controller`, `widgets`; files `<feature>_<role>.rs` is redundant with module paths (`example::data::repository`), but keep the `<feature>_<role>` naming if flat files are preferred for grep-ability.
4. **Dependency direction:** `widgets -> controller -> repository`. A widget never touches a repository.
   Rust: enforce at compile time by crate graph: UI crate depends only on controller-layer crate, which does not re-export repository types; the data crate does not depend on UI.
5. **Data providers only when needed:** single simple source: repository queries and converts itself. Two sources (local cache + server) or a heavy one (GraphQL, SQL, protobuf): each behind a data-provider interface. (See "Data providers".)
   Rust: Applies as-is: traits `FeatureLocalDataProvider` / `FeatureRemoteDataProvider`, repository holds `Arc<dyn ...>`.
6. **A feature = a screen (or a few related) + what belongs to it.** A model used by several features lives in the feature that owns it. (See "What a feature is".)
   Rust: Applies as-is (module ownership; other features `use crate::cart::models::Cart`).
7. **No use cases / interactors / "services"** between controller and repositories: a controller needing two repositories takes both. A repository never depends on another repository. (See "No use cases or services".)
   Rust: Applies as-is (constructor takes two `Arc<dyn Repo>`).
8. **Generated classes never cross a repository interface** (drift rows, GraphQL, OpenAPI, protobuf): repository returns the feature's own models. (See "Models at the data boundary".)
   Rust: Applies as-is: sqlx/rusqlite row mapping, `serde` DTO structs, `prost` types stay `pub(crate)`/private in the impl; the trait signature mentions only feature models.
9. **Class member order:** constructors and factories, static members, fields and getters, methods. (See "Member order".)
   Rust: Idiomatic analogue: struct def, `impl` with `new`/constructors, associated consts/fns, accessors, then methods; public before private. Optional enforcement via clippy restriction lint `arbitrary_source_item_ordering` (verify with the installed clippy before relying on it).
10. **Separate features for:** detail screen loaded by id (`x_detail`), create/update form (`x_creation`), delete action (`x_deletion`).
    Rust: Applies as-is (separate modules/crates).
11. **Models are immutable. Parse API JSON in a converter, not in widgets.**
    Rust: Structs are immutable unless bound `mut`; give fields no setters; converter = `impl TryFrom<ExampleDto> for Example` or a `fn example_from_json`, in `models/`.
12. **Every model constructor parameter is `required`, nullable ones too** (`required this.description` for a `String?`), so adding a field makes the compiler flag every construction site.
    Rust: Free by default: struct literals must name every field; `Option<String>` fields still must be written. Do NOT derive `Default` for models and do NOT use `..Default::default()`, and avoid `#[serde(default)]` on model fields (it hides a missing field). Mark public structs `#[non_exhaustive]` only if you want the opposite effect (you do not here).
13. **A control used by 2+ features goes to `lib/_core/widget/`.**
    Rust: UI crate `_core::widget` (or `shared_widgets` module). Toolkit dependent.
14. **No Provider/Riverpod/MobX/GetX/bloc/`Cubit` for widget state** (form fields, toggles, selections): it lives in the widget; controllers/blocs only for async work that can fail.
    Rust: Flutter-only reason; principle: ephemeral UI state stays in the UI layer (egui/iced local state, Leptos/Dioxus signals), only fallible async work goes through controllers. Toolkit dependent.
15. **Law of Demeter:** `car.start()`, not `car.engine.start()`. (See "Law of Demeter".)
    Rust: Applies as-is; keep fields private, expose methods. Data/value structs exempt as in the rule.
16. **Single source of truth:** each datum has one owner (database, repository, app-wide controller); others read from it, no copies. (See section.)
    Rust: Applies as-is; ownership model makes copies explicit (`Clone`), so avoid cloning owner data into UI state beyond view needs.
17. **Side effects** (network, disk, DB, timers, globals) happen in repositories and are started by controllers; models, converters, state getters, `build` are pure. (See "Side effects".)
    Rust: Applies as-is; pure = functions with no `&mut`/IO; `view`/render fns pure.
18. **User, user info, sessions are separate models**; never one `User` with everything. (See "Users, user info and sessions".)
    Rust: Applies as-is (three structs). Probably N/A for NoSleep (read-only, no login) but keep if Reddit OAuth is ever added.
19. **Shared code changes by adding:** mark old member `@Deprecated('Use x instead')`, remove a couple of releases later; to keep CI green ignore only `deprecated_member_use_from_same_package`, never `deprecated_member_use`. (See "Changing shared code".)
    Rust: `#[deprecated(since = "x.y", note = "Use x instead")]`; allow per call site with `#[allow(deprecated)]` (never crate-wide `#![allow(deprecated)]`). Cross-crate API checks: `cargo-semver-checks` 0.52.0 (updated 2026-12-02). For an app with a single owner this is low priority (open question).
20. **A model has only the fields the app reads**, not the whole payload. (See "Models at the data boundary".)
    Rust: serde ignores unknown JSON fields by default: do NOT add `#[serde(deny_unknown_fields)]`; the DTO lists only needed fields.
21. **Cache then fresh = two repository methods**; the controller picks the order. (See "Cache and network as two methods".)
    Rust: Applies as-is (`async fn cached_posts()` and `async fn fetch_posts()`).

## Feature architecture

### Project structure

Dart app tree: `lib/{main.dart, _core/ (utilities, widgets, config, localization), initialization/ (startup and the app's dependencies), authentication/, home/}`, `packages/{api_client, database, telemetry}/` (repo's own packages = pub workspace members), `test/` mirrors `lib/` (`test/_core/`, `test/authentication/`).
Rust: workspace root `Cargo.toml` with `members = ["crates/*"]`; tests: unit tests inline `#[cfg(test)]` next to code, integration tests in each crate's `tests/`. The "test/ mirrors lib/" rule becomes "tests live beside the module they test".

Dart package tree: `packages/api_client/lib/api_client.dart` (public API, exports from `src/`), `lib/src/` (code; other packages import only the public file), `test/` mirrors `lib/src/`.
Rust: `crates/api_client/src/lib.rs` with `pub use`, private modules; `tests/` for integration.

Monorepo (pub workspace, several apps): root `pubspec.yaml` named `<name>_workspace` with `workspace: [apps/*, packages/*]` and no `lib/`; `apps/{desktop (lib/main.dart, lib/_core/, lib/<feature>/, no src), server (Dart app)}`; `packages/{api_client, database, telemetry, ui}`; `scripts/`, `Makefile` run for every member; `docs/rules/` one set for the repo.
Rust: root virtual manifest `[workspace] members = ["apps/*", "crates/*"]` (or `packages/*` to keep names), `[workspace.package]` and `[workspace.dependencies]` for shared versions; `Makefile`/`cargo xtask`/`just` for scripts; commands `cargo build --workspace`, `cargo test --workspace`.

Bullets:
- An app's `lib/main.dart` and `lib/_core/` always exist; every other folder in an app's `lib/` is a feature. No `lib/src/` in an app (nothing imports an app).
  Rust: `src/main.rs`, `src/_core/` (a module; note leading underscore module names are legal but non-idiomatic: prefer `core_` or `shared`), one module per feature.
- A package keeps `lib/<package>.dart` (+ other public libs) in `lib/`, everything else in `lib/src/`. A package with features lays them out like an app (`lib/src/_core/`, `lib/src/<feature>/`).
  Rust: `lib.rs` + modules; feature modules inside the crate.
- Monorepo root has only the workspace pubspec, scripts, rules; new app/package added via FAgent's "Add to project" or a folder in `apps/`/`packages/` whose `pubspec.yaml` has `resolution: workspace` and the root's SDK constraint; scripts/`Makefile` walk `apps/*` and `packages/*`, so a new member needs no script change.
  Rust: a new crate under the glob is picked up automatically; member `Cargo.toml` uses `version.workspace = true`, `edition.workspace = true`, `foo = { workspace = true }`.
- `_core` holds only what belongs to no single feature; underscore sorts it before features; a feature is never named `_core`.
  Rust: module name convention only; sorting rationale is irrelevant to Rust (rustfmt sorts `mod` lines alphabetically within groups anyway).
- A `feature/` folder around the features adds a level without meaning. Existing layouts are kept; create only what is missing.
  Rust: Applies as-is.
- Use `example` as the placeholder for a real feature name. Do not invent another architecture unless surrounding code requires it.
  Rust: Applies as-is.

### Where the pieces live

Error pipeline = three shared parts + app glue. Table:

| Piece | Where |
| --- | --- |
| Log, queue, redaction, crash reporter gateway (`lib/telemetry.dart` whole module; `lib/portable.dart` web-safe part usable by code that also builds for web) | `packages/telemetry/` |
| Database (and the log's own database) | `packages/database/` |
| HTTP client, middlewares, `ExpectedException`, `RejectedException` | `packages/api_client/` |
| App glue: `ErrorUtil`, `isExpectedFailure`, the controller observer, `appZone`, the crash reporter | one app: `lib/_core/telemetry/`; monorepo: `apps/<app>/lib/_core/telemetry/` |

Rust: crates `telemetry` (tracing layers, redaction, optional `sentry` 0.49.6 gateway), `database` (SQLite + migrations), `api_client` (reqwest wrapper, middlewares, error enum), app glue in the app crate (`isExpectedFailure` equivalent: a `fn is_expected(&AppError) -> bool`). "Web-safe part" (`portable.dart`) maps to a crate feature flag / `cfg(target_arch = "wasm32")` split if the web target survives (open question).

- Each package has `lib/<name>.dart` + `lib/src/`, imported by its public library only. NO catch-all `core` package: a type belongs to the package that throws/uses it (`ExpectedException` and `RejectedException` live in `api_client`).
  Rust: Applies as-is; avoid a `common`/`core` junk-drawer crate; error types live in the crate that produces them.
- `isExpectedFailure` is the single place that decides whether a failure is expected; it stays in the app because only the app knows its exception types.
  Rust: Applies as-is (a method on the app error enum: `fn is_expected(&self) -> bool`).

### Commands for one package

Every package is a pub-workspace member: one `pubspec.lock` at root. Commands: `flutter pub get` (any folder, resolves workspace); `cd packages/<name> && flutter pub add <dependency>`; `cd packages/<name> && dart run build_runner build -d` (per package: `telemetry`, `database`) or `dart run build_runner build --workspace --delete-conflicting-outputs` at root / `make generate`; `cd packages/<name> && flutter test` / `make test` for all; DB tables/migrations change only in `packages/database/`.
Rust: one `Cargo.lock` at root; `cargo add -p <crate> <dep>`; `cargo test -p <crate>` / `cargo test --workspace`; codegen largely disappears (serde derives, sqlx macros, `build.rs` only if needed); `make generate` becomes unnecessary except `sqlx prepare` if sqlx offline mode is used. DB changes only in the `database` crate.

### Layers and dependency direction

Five layers: (1) UI: `example_config_widget.dart` creates and owns controllers. (2) UI state: `example_data_controller.dart` (a `ChangeNotifier`) holds filters, search, selection. (3) Business logic: `example_controller.dart` runs async work, holds `StateController` state. (4) Data: `example_repository.dart` talks to API, DB, files. (5) Models: `example.dart` domain entity.
Chain: `Widget <-> Controller <- Repository <- client or database`. No presenter, no interactor/use case. Strict direction `widgets -> controller -> data (repository)`; widgets, widget states, config-widget states and data controllers never hold a repository; if a widget needs data (quick replies, workers, settings) the controller fetches it and exposes it in state. Wrong: `deps.someRepository.loadData();` in a widget. Right: `late final _controller = MyConfigInhWidget.of(context).myController;` then `_controller.load()` in `initState`.
Rust: Applies as-is as layers; mapping: (1) UI crate view code; (2) UI-local state struct (toolkit-native); (3) controller struct with state enum published through `tokio::sync::watch` (or toolkit's message/command channel); (4) repository traits + impls; (5) model structs. Enforce "widgets never hold a repository" via crate boundaries. The config-widget/`InheritedWidget` mechanism is toolkit dependent.

### List / screen feature

Layout:
```
example/
  controller/example_controller.dart (+ example_controller.freezed.dart generated)
  data/example_repository.dart
  models/example.dart, example_json_converter.dart, example_permissions.dart (only when project has feature permissions)
  widgets/controllers/example_data_controller.dart (filters/search/local UI state, only when needed)
  widgets/desktop/example_desktop_widget.dart (only with a desktop UI)
  widgets/mobile/example_mobile_widget.dart (only with a mobile UI)
  widgets/example_config_widget.dart
```
- `example_config_widget.dart` creates controllers in `initState`, disposes in `dispose`, exposes via `ExampleConfigInhWidget extends InheritedWidget`.
- `ExampleConfigWidgetState` owns `load()` and `paginate()` when the feature loads and scrolls.
- With authentication: load data after sign-in (the project's authentication listener) when identity/permissions are needed; check permissions before loading and before showing create/update/delete/action buttons.
- Separate desktop and mobile UIs live in `widgets/desktop/` and `widgets/mobile/`, picked with `context.screenSizeMaybeWhen(orElse: () => const ExampleMobileWidget(), desktop: () => const ExampleDesktopWidget())`. Tablet only for a dedicated tablet UI. Single-platform projects use plain widgets.
- Templates: `example.dart`, `example_json_converter.dart`, `example_repository.dart`, `example_controller.dart`, `example_data_controller.dart`, `example_config_widget.dart`, `example_widget.dart`.
Rust: Applies as-is structurally: `example/{controller.rs, data.rs, models/{mod,example,json_converter}.rs, widgets/{desktop,mobile,config}.rs}`. Config widget = a constructor/"scope" struct creating controllers (`ExampleScope::new(deps: &Dependencies)`), `Drop` for dispose (controller's background task aborted on drop, e.g. `tokio_util::task::AbortOnDropHandle` or `JoinHandle::abort` in `Drop`). Responsive phone/tablet/desktop selection (`screenSizeMaybeWhen`) depends on the GUI toolkit (breakpoints in egui/iced/Slint/Dioxus). Permissions file: probably N/A for NoSleep.

#### Config widget navigation
- Navigable feature has a typed page `ExamplePage` whose child is its config widget; opens with `AppNavigator.push`; a static `open()` on the config widget keeps the call to one line (`context.screenSizeMaybeWhen(orElse: () => AppNavigator.push(context, ExamplePage(example: example)), desktop: () => desktopController?.setModule(exampleModule(example: example), clearModules: false))`).
- Screens open through the declarative navigator (`docs/rules/navigation.md`), never `Navigator.push(MaterialPageRoute(...))`. Dialogs and sheets stay `showDialog` / `Navigator.pop`.
- Desktop navigation (when a desktop shell exists) via `DesktopController.setModule(...)` and module factories; factories live in the project's home-module file (e.g. `lib/home/models/home_module_permission.dart`).
- Pass parameters through config widgets and module factories; no globals.
- `clearModules: false` for child/detail/create screens opened from another desktop module. When a module is opened to pick an object, capture `currentModule` and return with `desktopController.breadCrumbModule(currentModule)`.
Rust: Declarative navigation = a typed `enum Page { Feed{sort}, Article{id}, Search, BugReport }` plus a navigation stack/router in the UI crate; "pass params, no globals" applies as-is. `AppNavigator`, `DesktopController.setModule`, breadcrumb modules are toolkit dependent (egui: manual enum state; iced: message-driven screens; Dioxus/Leptos: `dioxus-router`/`leptos_router`; Slint: window/property based). Open question.

### Creation / update feature
```
example_creation/
  controller/example_creation_controller.dart
  data/example_creation_repository.dart
  widgets/controllers/example_creation_data_controller.dart
  widgets/desktop/..., mobile/... (as needed)
  widgets/example_creation_config_widget.dart
```
- Forms are separate features: save state independent of the list.
- Form state in `example_creation_data_controller.dart`, a `ChangeNotifier` holding an immutable draft until save; widgets read/write only through it, then call `scope.save()`.
- The async controller uses `DroppableControllerHandler` (calls arriving while busy are dropped).
- Create and update can share a controller and repository interface; if POST and PATCH differ: `ExampleCreationRepositoryImpl` and `ExampleUpdateRepositoryImpl` in the same file.
- A form that can open as a dialog gets an `openDialog()` factory, dialog body wrapped in `ScaffoldMessenger` so snackbars work.
Rust: Applies as-is. NoSleep's GitHub-issue bug-report form = `bug_report` feature (analogue of `x_creation`): draft struct in UI-local state, `submit()` on a controller, `DroppableControllerHandler` = ignore submit while one is in flight (`AtomicBool`/`watch` state check, or a `tokio::sync::Semaphore(1)` with `try_acquire`). Dialog/snackbar wrapper is toolkit dependent.

### Deletion feature
```
example_deletion/
  controller/example_deletion_controller.dart
  data/example_deletion_repository.dart
  widgets/example_deletion_config_widget.dart, example_deletion_dialog_widget.dart
```
- `DroppableControllerHandler`. Config widget exposes a static `show(...)` (`showDialog` with `ExampleDeletionConfigWidget(exampleId:, onSuccessfullyDelete:, builder: ... const ExampleDeletionDialogWidget())`).
- Dialog uses `StateConsumer<ExampleDeletionController, ExampleDeletionState>` and closes itself on `ExampleDeletion$SuccessfulState`; call the success callback BEFORE closing so the parent can reload.
- Use the project's confirmation dialog (e.g. `AdaptiveDialogWidget`, shows `inProgress` for `ExampleDeletion$ProcessingState`, `onConfirm` calls `_controller.delete(_scope.exampleId, onMessage: ...)`) or the local style.
- Config widget code: `initState` reads `DependenciesScope.of(context)` and builds `ExampleDeletionController(exampleDeletionRepository: ExampleDeletionRepositoryImpl(apiClient: dependencies.apiClient))`; `dispose` disposes it; `build` wraps `widget.builder(context)` in `ExampleDeletionConfigInhWidget(state: this, ...)`. Runnable pieces in `docs/rules/controllers.md` (`example_deletion_controller.dart`, `example_deletion_dialog.dart`).
Rust: Probably NOT needed for NoSleep (no deletions) unless local cache clear/"hide post" is added; if so same shape. Callback-before-close ordering applies as-is.

### By-id loader feature
```
example_by_id/
  controller/example_by_id_controller.dart
  data/example_by_id_repository.dart, example_json_converter.dart (if the response needs its own)
  widgets/example_by_id_config_widget.dart, example_by_id_edit_loader_widget.dart
```
- For a caller that has only an id while the destination needs the full model.
- A detail screen loaded by id is its own feature, separate from the list linking to it (`receipts` -> `receipt_detail`): independent controller, load state, repository.
- Config widget receives the id, creates the by-id controller and calls `load(id)` at once.
- Loader widget listens for `SuccessfulState`, closes the loading dialog, then opens the destination (mobile `AppNavigator.push`, desktop `desktopController.setModule`).
- On `ErrorState` the listener shows the error with a retry (`() => controller.load(id)`); state returns to `idle` right after, so the builder never shows the error.
Rust: Applies directly to NoSleep: `article` feature (`article_detail` loaded by post id from the feed or a deep link) separate from `feed`. "Error is a moment (state back to idle)" = emit error as a one-shot event (e.g. `tokio::sync::broadcast`/`mpsc` event channel, or an `Option<Error>` the UI takes and clears) rather than a sticky state. Toolkit dependent in rendering.

### Single source of truth
- Every datum lives in one place, its owner; copies go stale (two widgets with their own list disagree).
- Owner = where data is really kept (server or local DB behind a repository, or an app-wide controller for app state such as authentication, selected store).
- A screen's controller holds what the screen shows, read from the owner; a view, not a second owner. A list watches the repository's stream (or reloads) rather than patching its own copy. That stream comes from the store (a database `watch()`), NOT from a `StreamController` in the repository (see repositories.md "No state in a repository").
- A change goes to the owner first (repository writes it); everyone showing the data learns from the owner: stream emits or list reloads.
- App-global values (selected store, active organisation) are read from their owner by the repository on each call, not copied into every controller and widget.
Rust: Applies as-is. Gap: drift's `watch()` has no direct Rust equivalent (see repositories.md Rust notes: DB wrapper owns a change-notification broadcast, built on rusqlite `hooks`/update_hook, or re-query after own writes). For NoSleep sort mode / selected subreddit = app-wide settings owner read by the repository per call.

### Models and JSON converters
```
models/ example.dart, example_json_converter.dart, example_permissions.dart (only when needed)
```
- Models `@immutable` with final fields (or freezed). `copyWith` takes `ValueGetter<T?>?` for nullable fields so a value can be cleared (`description: () => null`).
  Rust: `#[derive(Clone, Debug, PartialEq)]` struct; "copyWith" = struct update syntax (`Example { name: x, ..old.clone() }`); clearing an Option is just `description: None` in that syntax, so the `ValueGetter` trick is not needed. If a builder-style `with_*` is wanted, use `Option<Option<T>>` for nullable fields.
- No `equatable`: freezed-generated `==`/`hashCode` or hand-written (`other is Example && other.id == id && ...`, `Object.hash(id, name)`).
  Rust: `#[derive(PartialEq, Eq, Hash)]` (floats: no `Eq`/`Hash`); no extra crate needed.
- API parsing is a `Converter<Map<String, Object?>, Example>`; snake_case API keys stay in converters/repositories, not widgets.
  Rust: private DTO structs with `#[derive(Deserialize)]` (+ `#[serde(rename = "...")]` or `rename_all = "snake_case"`) and `impl TryFrom<Dto> for Example` (or `From`); crate `serde` 1.0.230 + `serde_json` 1.0.157. DTOs are `pub(crate)`.
- Parse backend numbers tolerantly: `double.tryParse('${json['amount']}')`, `int.tryParse('${json['id']}')`.
  Rust: tolerant `deserialize_with` helpers, or `serde_with` 3.25.0 (`DisplayFromStr`, `PickFirst<(_, DisplayFromStr)>`) to accept int-or-string; Reddit's JSON is stable, so only apply where needed (e.g. `created_utc` is a float).
- No private `_exampleFromJson` helpers in widgets/repositories when parsing belongs in `models/example_json_converter.dart`.
  Rust: Applies as-is (conversion lives with the DTO in the data/models module, never in UI code).

### Models at the data boundary
- A repository's interface speaks only feature models (`Category`, `Product`); what transport/DB generates stays inside the impl and is converted there. Example `CategoriesRepositoryImpl implements ICategoriesRepository`: `categories({int page = 1, int itemsPerPage = 20})` selects with `limit(itemsPerPage, offset: (page - 1) * itemsPerPage)`, maps rows with `const CategoryFromTableConverter().convert`; "the drift row type never leaves this method".
- Drift rows, GraphQL/OpenAPI/protobuf classes and raw JSON maps are converted to models inside the repository impl (or the data provider's impl), by a converter in `models/` (`category_from_table_converter.dart`, `example_json_converter.dart`); they never appear in a repository interface, controller or widget.
- Reason: transport changes (REST -> GraphQL -> protobuf, backend reshapes responses); only the converter knows the wire format, so a change stays in one file.
- No hand-written "remote" and "local" model pairs with the repository copying one into the other: one model per concept; converter maps wire or table format to it.
- The model has the fields the app reads and no others; converter picks them and ignores the rest (a book's editions, reviews, author birth date when the screen shows title and cover); fields are added when a screen needs them.
- When one model needs two sources (user + address), the repository awaits both and builds the model in a private method; no new class between.
Rust: Applies as-is: `impl From<Row> for Category` / `TryFrom<&rusqlite::Row>`; `async fn categories(&self, page: u32, items_per_page: u32) -> Result<Vec<Category>, RepoError>`; joins via `tokio::try_join!`. Pagination note: Reddit uses cursor (`after`) not page/offset; model it as a `Page { items, after: Option<String> }`.

### Data providers
Three levels: **Client** (database, HTTP client, executor): small API that runs a request (`Future<Response> execute(Request request)`) or a query; created once at startup, shared. **Data provider** (DAO, adapter): uses one client via constructor, returns the feature's models, decodes inside itself. **Repository** (facade): uses one or more data providers; what the controller talks to.
- Single simple source (one drift table, one REST endpoint): repository queries and converts itself (as `CategoriesRepositoryImpl`). Two sources or a heavy one: each gets a data provider: interface in the feature's `data/` folder, impl named after its technology; repository works with interfaces only.
- Wiring: `FeatureController(repository: FeatureRepositoryImpl(local: FeatureLocalDataProvider$SQLiteImpl(database: database), remote: FeatureRemoteDataProvider$GraphQLImpl(client: graphQLClient)))`.
- Interface `abstract interface class IFeatureLocalDataProvider { Future<Item?> itemById(String id); }`; impl `final class FeatureLocalDataProvider$SQLiteImpl implements IFeatureLocalDataProvider` (naming `<Feature><Local|Remote>DataProvider$<Technology>Impl`); drift row ends inside: `return row == null ? null : Item(id: row.id, name: row.name)`.
- Layout example: `lib/authentication/{models/user.dart, data/auth_repository.dart + auth_local_data_provider.dart + auth_remote_data_provider.dart, controller/auth_controller.dart, widgets/auth_screen.dart + auth_form.dart}`.
- No implementation type in a provider's interface: no drift rows, GraphQL/protobuf classes, no `Database` or client types; the repository does not even import them.
- Every method of a repository and data provider is async (`Future` or `Stream`) even if today's impl is synchronous.
- No DTOs between provider and repository (provider already returns the feature model). A `Map<String, Object?>` of plain values is an acceptable shortcut for an argument/result, never one holding generated types.
- The repository decides what comes from where (cache when the server fails, write-through); providers know nothing of each other. Screen showing both -> "Cache and network as two methods".
Rust: Applies as-is. NoSleep case: `PostsRemoteDataProvider` (Reddit JSON over reqwest) + optional `PostsLocalDataProvider` (SQLite cache) behind traits; names like `FeatureLocalDataProvider$SQLiteImpl` are not valid Rust identifiers (`$`), use `FeatureLocalDataProviderSqlite` / `SqliteFeatureLocalDataProvider`. Sync-today-async-later: rusqlite is blocking, so wrap in `tokio::task::spawn_blocking`/`tokio-rusqlite` 0.10.0 (updated 2026-11-20) and expose `async fn`.

### Several services behind one interface
- When the app sends the same calls to several services (analytics to Firebase Analytics and PostHog, logs to console and Sentry), callers depend on ONE interface: one impl per service plus one that forwards to a list. Adding/dropping a service changes the list built at startup (an initialization step), not callers.
- The merged impl catches each service's error itself: `Future.wait` waits for all futures then throws the first error, so one failing service would fail the caller's action. (When the caller needs every failure, see "Waiting for several futures" in `docs/rules/dart.md`.) Analytics: `IAnalyticsReporter`, one class per event, `MergedAnalyticsReporter` (`docs/rules/analytics.md`).
Rust: Applies as-is: `struct MergedReporter(Vec<Arc<dyn Reporter>>)`; use `futures::future::join_all` (does not short-circuit, unlike `try_join_all`) and log each `Err`. For logs specifically, `tracing_subscriber::Registry` with several layers is the idiom. NoSleep likely has no analytics (open question).

### What the repository does
- A repository juggles sources and results: cache, ask server when cache empty, save answer. With one source a method just passes the call on (fine).
- Example `ProductsSyncRepositoryImpl implements IProductsSyncRepository` (fields `_remote: IProductsSyncRemoteDataProvider`, `_local: IProductsLocalDataProvider`, `_preferences: SharedPreferences`): `sync()` reads `products_synced_at`, fetches `productsChangedSince(since)` and `deletedSince(since)`, `_local.save`, `_local.delete`, and ONLY if both saved/removed moves the sync mark via `setString('products_synced_at', clock.now().toIso8601String())` (a failed save leaves the mark so the next sync re-fetches); `clear()` passes through to `_local.clear()`. Uses `clock.now()` (package `clock`) for testable time.
- Providers already return models, so the repository converts nothing; it decides order and policy (cache first, write through, what a failure leaves behind).
- A repository whose methods all pass to one provider = the provider is not needed: query in the repository.
- Some projects call providers "data sources" (`IProductsLocalDatasource`); same role.
Rust: Applies as-is; "advance the mark only after a successful save" = do the writes in one SQLite transaction together with the mark (store the mark in a table, not a prefs file). Testable clock: inject `Arc<dyn Clock>` trait or pass `now: impl Fn() -> OffsetDateTime`; no crate needed.

### Cache and network as two methods
- When the screen shows stored data at once and the server's when it arrives, the repository offers two methods, not one merging them: `cachedProducts()` reads local copy, `fetchProducts()` asks server and saves the answer. The controller calls them in the order the screen needs and decides what a failure of the second means (keep cached rows, show error). See "Cached data first, then fresh" in `docs/rules/controllers.md`.
- Why: one `Future` cannot return two answers; a `Stream` emitting cache then server hides which value is which and what an error after the first means. Each method stays a plain call a test fakes in one line. A screen needing one answer (background refresh, by-id lookup) calls one.
Rust: Applies as-is (`cached_posts()`, `fetch_posts()`); do not return `impl Stream` merging them. Good fit for NoSleep offline reading.

### What a feature is
- One screen or a few tightly related, plus everything belonging to them; or a functionality group with few imports from other features. Typically 1-2 screens, a few widgets, models, 1-3 controllers, 1 repository, 1-2 data providers.
- A model/repository/logic used by two features lives in the feature responsible for it; the other imports it (cart models/logic live in `cart`, whatever other screens show the cart). Moves to `_core/` only if it belongs to no feature (app-wide models in `_core/model/`, database, API client).
- One feature's repository never calls another feature's repository logic. When two features are really one, merge them; until then the controller needing both takes both interfaces.
- Each feature asks its own repository for exactly what it shows (first five items, ones dated from tomorrow) rather than loading all and filtering in controller/widget.
Rust: Applies as-is (module ownership with `pub use`). For NoSleep: features `feed`, `search`, `article` (detail + comment tree), `bug_report`, `settings`; `_core` = Reddit API client, models shared by feed/search/article (a `Post` belongs to... decide owner: `feed` or `article`; keep a single `post` owner and import it).

### Users, user info and sessions
- Never merge into one model, client or server. **`User`**: immutable, who the user is (id/email, rarely changing); holds no tokens (those live in the authentication session so a refresh does not rebuild screens; see "Tokens" in `docs/rules/security.md`). **`UserInfo`**: mutable, changes often (name, age, bio, avatar), loaded/edited on its own. **`Session`**: one signed-in device (device, sign-in time, IP), immutable for its lifetime; a user has a list of active sessions. **Roles and permissions** are their own model.
- A JWT combines user and session; the client often does not need the user: server identifies from the token the auth middleware attaches. A local DB seldom plans for several users per device; decide deliberately.
- Firebase Auth: Firebase owns the user. Trust only its streams: `authStateChanges()` (sign in/out), `userChanges()` (profile fields). Do not read `currentUser` to decide anything (restored asynchronously, `null` at first). Do not store the `User` yourself; an app-wide controller listens to the stream and publishes the user, widgets get it from an `InheritedWidget`.
Rust: Applies as-is for any auth; Firebase part is Flutter-only (no Firebase in NoSleep). NoSleep reads public Reddit JSON, so likely N/A. Tokens in OS keychain via `keyring` 4.2.0 if OAuth is added.

### Repositories (architecture.md section)
- `abstract interface class IExampleRepository` + `ExampleRepositoryImpl` receiving services (API client, database, ...) via constructor and doing request + conversion itself, or, with several sources, receiving data providers.
- App-global scope values (selected store, active organisation) read by the repository on each call (takes `SharedPreferences` or the scope service in its constructor). Only per-screen query parameters (filters, search terms, ids) travel through `load(...)` / `paginate(...)`.
Rust: Applies as-is (`struct ExampleRepositoryImpl { api: Arc<dyn ApiClient>, settings: Arc<dyn SettingsStore> }`).

### No use cases or services
- Use cases/interactors/"services" come from backend monoliths; on the client they only add classes calling each other.
- A controller needing two repositories gets both via constructor (`repo1.method(); repo2.method();`). Two controllers reacting to each other do so through the owning widget (`addListener`), as in "Multiple controllers in one feature" of `docs/rules/controllers.md`.
- A repository never takes another repository in its constructor and never uses another feature's repository/logic; when that seems needed the feature was split: controller takes both interfaces.
- Logic shared by several methods of one repository = a private method of the impl, not a new class.
- Transactions live in the database, not above it. Several controller calls are never atomic. Two writes that must succeed together = one repository method running one DB transaction (`_database.transaction(() async { ... })`) or one backend endpoint. Something only being prepared (a cart before checkout) is plain state until that single write.
- A project already having a use-case layer keeps it where present; new code does not mix styles in one feature.
- Whoever proposes a use-case layer shows the code: same feature with and without, tests covering both equally. Otherwise not added.
Rust: Applies as-is. Transactions: `rusqlite::Connection::transaction()` / `sqlx::Transaction`, one repository method per atomic unit.

### Local database tables
- Add a Drift table only for offline drafts or local persistence. See `docs/rules/repositories.md`.
Rust: Applies as-is; for NoSleep add a table only if offline cache/saved posts/read-state is wanted (open question).

### Localization
- All visible widget text is localized: add every key to every `.arb` file (`lib/_core/localization/intl_en.arb`, `intl_ru.arb`), use `Localization.of(context).exampleKey`, reuse keys first, never hardcode text, never edit generated localization files.
Rust: Flutter `.arb`/`gen-l10n` has no direct equivalent. Options: Project Fluent via `fluent-bundle` 0.16.0 / `fluent` 0.17.0 (updated 2025-05, about 19 months old, stable but flag as possibly slow-moving) with `i18n-embed` 0.16.0 (2025-07), or `rust-i18n` 4.2.4 (updated 2026-09-29, active; YAML/JSON/TOML locale files, `t!("key")` macro, compile-time embedded). Recommend `rust-i18n` for simplicity unless Fluent's plural/gender grammar is needed. Rule "no hardcoded text, every key in every locale file" applies as-is; add a test that all locale files have identical key sets. Toolkit may bring its own i18n (Slint `@tr`, gettext).

### Reusable widgets
- A control in more than one feature goes to `lib/_core/widget/`; keep feature-specific UI in the feature; promote only genuinely reused controls. Reuse existing common widgets for tables, filters, reset/cancel buttons, status pills, empty/error/loading states, image viewers and shimmer placeholders.
- With a design system (a `ui_library` package, `lib/_core/widget/` with design tokens), build screens from its components/tokens. If a component is missing, ask before adding: a new shared component is a design decision; styling inline forks the design.
Rust: Applies as-is conceptually: UI crate `shared_widgets` + a `theme` module holding design tokens (the dark horror palette) used by all screens. Widget toolkit dependent (egui `Style`/`Visuals`, iced `Theme`, Slint globals/`export global`).

### Widgets
- `StatefulWidget` for complex/root widgets and anything owning controllers, listeners, scroll state, text controllers, focus nodes or animations; `StatelessWidget` for small widgets (under 30-50 lines) rendering constructor values only. Unsure for a parent: stateful.
- Keep `*_desktop_widget.dart` / `*_mobile_widget.dart` as screen composition files; split cards, rows, filter bars, actions into sibling files. No `part` / `part of`.
- Business logic stays in controllers, scopes and data controllers; extracted widgets get values and callbacks via constructors.
- UI state in `widgets/` uses `ChangeNotifier` data controllers; no Provider, Riverpod, MobX, GetX, BLoC.
- Observe a `ChangeNotifier` with `ListenableBuilder`. Use `const Foo({super.key})`.
- Read a feature scope with `late final _scope = ExampleConfigInhWidget.of(context);` and take controllers from it.
Rust: Flutter-only in mechanics (stateful/stateless, `ListenableBuilder`, `const` constructors, `part`). Principles that carry over: small leaf views take values + callbacks, no business logic in views, one file per card/row/filter bar, no `include!`-style splitting. Concrete form depends on the GUI toolkit (immediate-mode, Elm-style, or signals).

### Steps for a new feature
1. Create `lib/<feature>/{models,data,controller,widgets}` (only what is needed); in a package `lib/src/<feature>/`; in a project with own layout, where its features are.
2. Model and converter, repository interface + Impl, freezed states and controller.
3. Config widget (controllers in `initState`, disposed in `dispose`) and screen widgets.
4. Register app-wide services in the dependency initialization (`docs/rules/dependencies.md`).
5. Localize every visible string.
6. `dart run build_runner build --workspace --delete-conflicting-outputs && dart format lib/` (drop `--workspace` in a non-workspace project; see `docs/rules/generated-files.md`).
7. Unit-test controller and repository with fakes.
Rust: Same order; step 6 becomes `cargo fmt && cargo clippy --workspace --all-targets -- -D warnings` (no codegen step; sqlx offline `cargo sqlx prepare` only if sqlx is used). Step 7: hand-written fakes implementing the traits (preferred, matches "fakes"); `mockall` 0.15.0 (2026-06-28) only where a fake is laborious.

## Changing shared code
- Code other people/packages call (shared package, `_core/`, API other teams/apps use) changes by ADDING, not removing: do not delete a public class/method nor change what an existing method takes/does in a big way. Add the new one, move callers, mark the old one: `@Deprecated('Use fetchProducts(page:) instead. Will be removed in 3.0.') Future<List<Product>> loadProducts() => fetchProducts(page: 0);`
- Remove a couple of releases later once nobody calls it; old branches keep compiling, merges stay simple.
- The message names the replacement and when the old member goes ("Will be removed in 3.0", "when the new analytics is live").
Rust: Applies as-is with `#[deprecated(since = "2.1.0", note = "Use fetch_products(page) instead; removed in 3.0")]`. For a single-owner app this is mostly relevant to workspace-internal crates; low priority (open question).

### Deprecations, `flutter analyze` and CI
- Analyzer reports deprecated use under two names (Dart 3.13, `flutter_lints` 6): `deprecated_member_use` (member from another package: SDK, pub package, or another package of the same repo via path dependency; info, on by default); `deprecated_member_use_from_same_package` (declared in the same package, e.g. `lib/_core/` called from a feature; a lint, off in `flutter_lints`, reported only when enabled under `linter: rules:`, then as info).
- `flutter analyze` exits 1 on any info (`dart analyze` only with `--fatal-infos`), so a reported deprecation fails CI until every caller moves.
- With the same-package lint enabled, let CI pass with callers still to move via `analyzer: errors: deprecated_member_use_from_same_package: ignore`. The `@Deprecated` message still tells the next dev.
- NEVER ignore `deprecated_member_use` in `analysis_options.yaml` (hides SDK/package deprecations, the warning before an upgrade breaks the build). A caller in another repo package that cannot move yet gets `// ignore: deprecated_member_use` on that line, removed with the old member.
- Do not pass `--no-fatal-infos` (every `flutter_lints` rule is an info; it disables the whole lint check).
- New version lives next to the old under a versioned name, old says what replaces it: `getChatUpdatesV2` beside `@Deprecated('Use getChatUpdatesV2 ...') getChatUpdates`, or `ChatRepository$HttpImpl$V2` beside `$V1` (impl named after technology, then version).
- Private code of one feature, with every caller in the same change, is simply changed.
Rust: Equivalent: rustc's `deprecated` lint (warn by default) + `cargo clippy -- -D warnings` in CI fails on any use. Mirror the rule: per-call-site `#[allow(deprecated)]` with a comment, never crate-wide `#![allow(deprecated)]`, never drop `-D warnings`. Versioned names as `get_chat_updates_v2`. The "two lint names" distinction does not exist in Rust (same-crate and cross-crate use share the `deprecated` lint).

## Member order
Order: (1) constructors and factory constructors; (2) static fields and methods; (3) instance fields and getters (and setters); (4) methods (overrides like `build`/`dispose` included), public before private. Example `ProductsController extends StateController<ProductsState>`: constructor, `static const int pageSize = 50;`, `final IProductsRepository _repository;`, `bool get isEmpty`, `void load() => handle(...)`, `void _reset()`.
Rust: Idiomatic ordering: type definition, `impl` block with `pub fn new(...)` first, associated consts, accessors/getters, public methods, private methods. Trait impls in separate `impl Trait for X` blocks after. Optional clippy `arbitrary_source_item_ordering` (verify).

## Side effects
- A side effect = any change outside the function (write a field/global, network, file/DB, timer, logging). A pure function's result depends only on its arguments. Effects make code hard to test, cause surprising bugs, cost time; keep them in known places:
  - Repositories and data providers do the I/O.
  - Controllers start effects (call the repository) and publish the result as state.
  - Everything else is pure: models and `copyWith`, converters, state getters, validation, formatting, calculations; plain functions without dependencies, tested without fakes.
  - **`build` is pure**: never starts a request, calls a controller's `load`, writes a field or `setState`; effects start in `initState`, a listener or event handler (`onPressed`).
  - Make effects visible: an I/O method returns a `Future`/`Stream` and its dependencies come through the constructor so tests can replace them.
Rust: Applies as-is, and Rust makes it checkable: pure fns take `&self`/values and no IO; `async fn` signature = visible effect. The "build is pure" rule maps to the toolkit's view/render function (egui `update`, iced `view`, Dioxus/Leptos component bodies must not spawn work except inside effects/event handlers); toolkit dependent.

## Law of Demeter
- An object talks only to direct collaborators: itself, its fields, its parameters, objects it creates; not `a.b.c()`. Bad: `Driver.drive(Car car) { car.engine.start(); }`; good: `Car.start() => _engine.start()` with `_engine` private and `Driver` calling `car.start()`.
- Here: widget calls `controller.load()`, never `controller.repository.load()`; controller asks its repository, never the repository's API client or database.
- Expose the action, not the part: add the method to the owner of the part.
- Exempt: data/value objects (`state.data.products`, `product.price.amount`) and fluent APIs/builders (`a..b()..c()`, `query.where(...).orderBy(...)`).
Rust: Applies as-is (private fields, forwarding methods); iterator chains and builders are exempt by the same rule.

## Examples (templates; each "adjust imports, place per layout")

- `example.dart`: `@immutable class Example` with `const Example({required this.id, required this.name, required this.description})`, fields `int id`, `String name`, `String? description` (still `required`), `copyWith({int? id, String? name, ValueGetter<String?>? description})`, `==` via `identical || other is Example && ...`, `hashCode => Object.hash(id, name, description)`.
  Rust: `#[derive(Clone, Debug, PartialEq, Eq, Hash)] pub struct Example { pub id: i64, pub name: String, pub description: Option<String> }`.
- `example_config_widget.dart`: `ExampleConfigInhWidget extends InheritedWidget` (`state`, `of(context)` via `getElementForInheritedWidgetOfExactType`, assert found, `updateShouldNotify => false`); `ExampleConfigWidget extends StatefulWidget(builder: WidgetBuilder)`; `ExampleConfigWidgetState` with `late final ExampleController exampleController; late final ExampleDataController exampleDataController;`, `initState` reads `DependenciesScope.of(context)`, builds `ExampleController(repository: ExampleRepositoryImpl(service: dependencies.exampleService))`, creates data controller, calls `load()`; `dispose` disposes both; `load() => exampleController.load(query: exampleDataController.query)` (the active filter lives in the data controller and is passed on every call); `build => ExampleConfigInhWidget(state: this, child: widget.builder(context))`.
  Rust: a `ExampleScope { controller: ExampleController, data: ExampleDataState }` built from `&Dependencies` with `Drop` cleanup; toolkit dependent in how it is exposed.
- `example_controller.dart`: freezed `sealed class ExampleState` with four states each carrying `examples`: `ExampleState.idle({@Default(<Example>[]) examples}) = Example$IdleState`, `.processing({required examples}) = Example$ProcessingState`, `.successful(...) = Example$SuccessfulState`, `.error({required examples, required Object error}) = Example$ErrorState`; flag is a getter (`bool get isEmpty => examples.isEmpty`), not a state. `final class ExampleController extends StateController<ExampleState> with SequentialControllerHandler`; `load({String query = ''}) => handle(() async { setState(processing(examples: state.examples)); final examples = await _repository.examples(query: query); setState(successful(...)); }, error: (e, st) async => setState(error(examples: state.examples, error: e)), done: () async => setState(idle(examples: state.examples)))`. One controller = one domain concern; filter arrives as an argument, controller keeps no query field; every error reaches the controller observer first; reporter keeps expected answers out of crash reports.
  Rust: `enum ExampleState { Idle{examples}, Processing{examples}, Successful{examples}, Error{examples, error: Arc<AppError>} }` (or a struct `{ examples, status }`); controller owns `tokio::sync::watch::Sender<ExampleState>`; `load` spawns a task: set Processing, await repository, set Successful, on `Err` set Error, finally Idle. `SequentialControllerHandler` = serialise via `tokio::sync::Mutex`/mpsc queue; `DroppableControllerHandler` = skip if busy; (`ConcurrentControllerHandler` = plain spawn). Crates: `tokio` 1.54.1 (`sync` feature); no extra crate required. Observer = a `tracing` event on every error.
- `example_data_controller.dart`: `ChangeNotifier` holding `_query`, `setQuery(value)` notifies only if changed.
  Rust: plain struct with `fn set_query(&mut self, v)`; notification mechanism toolkit dependent.
- `example_json_converter.dart`: `ExampleJsonConverter extends Converter<Map<String, Object?>, Example>`, `const` constructor, `convert` builds with `int.tryParse('${input['id']}') ?? 0`, `'${input['name'] ?? ''}'`, `input['description'] as String?`.
  Rust: `impl TryFrom<ExampleDto> for Example`; defaults explicit.
- `example_repository.dart`: stand-in `abstract interface class ExampleService { Future<Map<String, Object?>> get(String path, {Map<String, Object?>? queryParameters}); }`; `abstract interface class IExampleRepository { Future<List<Example>> examples({String query = ''}); }`; `final class ExampleRepositoryImpl implements IExampleRepository` with `const ExampleJsonConverter _converter`, GET `/examples` with `{'q': query}`, takes `body['data']`, returns `const <Example>[]` if it is not a list, else maps `whereType<Map<String, Object?>>()`.
  Rust: `#[async_trait] trait ExampleRepository { async fn examples(&self, query: &str) -> Result<Vec<Example>, RepoError>; }`; impl parses with serde into `Listing { data: Vec<Dto> }`.
- `example_widget.dart`: screen reads controllers from the config widget scope (`late final _scope = ExampleConfigInhWidget.of(context)`), search `TextField` inside `ListenableBuilder` (ChangeNotifier observed with `ListenableBuilder`, not `ValueListenableBuilder`) calling `_dataController.setQuery(value); _scope.load();` on submit; `StateConsumer<ExampleController, ExampleState>` with a `listener` that shows a snackbar with a "Try again" action when `newState is Example$ErrorState` (an error is a moment, shown from the listener, not the builder) and a `builder` that switches: `Processing` with empty `examples` -> spinner, otherwise `ListView.builder`. Visible text literal only for template self-containment; in projects from `Localization.of(context)`.
  Rust: toolkit dependent; keeps the same behaviours: spinner only when processing with no data, error as a one-shot event with Retry, search triggers `load`.

---------------------------------------------------------------------------------------------------

# PART 2: repositories.md

## Rules (top-of-file list)

1. `abstract interface class IFooRepository` + `final class FooRepositoryImpl implements ...`; services (API client, database, file system, processes) via constructor.
   Rust: trait `FooRepository` + `struct FooRepositoryImpl`; `Arc<dyn Trait>` fields; constructor `fn new(...) -> Self` (sync).
2. App-global scope values (selected store, organisation) read by the repository, not passed through widgets/controllers; only per-screen filters and ids travel through `load(...)`.
   Rust: Applies as-is (repository holds `Arc<dyn SettingsStore>` and reads per call).
3. A `Stream`-returning method must always close its stream: `onListen`/`onCancel`, or an `async` wrapper with `close()` in `finally`. One value: `Stream.value` / `Stream.fromFuture`. A `StreamController` without guaranteed `close()` is a bug.
   Rust: Streams end when the producer ends or the consumer drops the stream. Build streams with `async-stream` 0.3.6 `stream!` / `futures::stream::unfold`/`iter`/`once`; if an mpsc channel is used, the sender dropping closes it. One value: `futures::stream::once(fut)`. See "Stream-returning methods".
4. A repository holds no state: no `StreamController`, subscription, cache or connection in fields, hence no `dispose`. A returned stream comes from the source (drift `watch()`, Firestore `snapshots()`) or from a controller the method creates and closes itself. (See "No state in a repository".)
   Rust: Applies as-is: struct fields are only injected `Arc<dyn ...>` handles (and config). A `reqwest::Client`/connection pool inside the API client is a shared dependency owned by `Dependencies`, not repository state.
5. Create-vs-update is decided in the repository, not controller/widget.
   Rust: Applies as-is (`async fn save(&self, draft)` picks POST vs PATCH or INSERT vs UPDATE/`ON CONFLICT`).
6. Catch an error only to handle it or pass on with `rethrow`. A `throw` inside a `catch` only for turning the server's code into the app's own exception at the boundary (an `APIClientException$Client` with `{"code": "email_taken"}` into `RejectedException`), with the original stack trace. (See "Errors".)
   Rust: `?` = rethrow; `map_err` only at the boundary to turn a server code into a typed error; keep the source via `#[source]`/`#[from]` (thiserror) so the chain is preserved.
7. A failure the user can act on is thrown at the boundary as a subtype of `ExpectedException`; one that code above the data layer handles in its own way gets its own type in a sealed family; an unknown backend code is rethrown. (See "A type for each failure the app acts on".)
   Rust: `enum` per feature with `thiserror::Error`; an `is_expected()` method; unknown code -> a generic variant that carries the source.
8. Failure is thrown, never returned: no `Result`, `Either`, `DataOrException`. `return null` from a `catch` and `.ignore()` on a future are swallows. (See "Errors".)
   Rust: INVERTED. Rust's native mechanism IS `Result<T, E>`; "one mechanism" is satisfied by using only `Result` + `?` (no panics for control flow, no `Option`-as-error, no custom `Either`). The rule's real intent (never swallow, keep the stack/cause chain) maps to: no `.ok()`, no `let _ = fallible()`, no `unwrap_or_default()` on a fallible call without a comment, no `if let Ok(..)` that drops `Err`, no dropped `JoinHandle`s of fallible tasks.
9. An operation the user can cancel owns one `Disposer` and takes a `CancellationToken`. (See "Cancelling a multi-step operation".)
   Rust: `tokio_util::sync::CancellationToken` (tokio-util 0.7.20) and RAII/explicit async cleanup. See below.
10. Local data goes to SQLite (drift) or, for a few small settings, `shared_preferences`; never `hive`, `isar`, `get_storage`. (See "Local storage".)
    Rust: SQLite via rusqlite/sqlx; small settings in a typed settings file or table; avoid KV stores without migrations.
11. Text and JSON from the network are decoded from bytes as UTF-8: `ApiClient` does it for JSON; code reading `package:http` directly uses `utf8.decode(response.bodyBytes)`, not `Response.body`. (See "Decoding response bodies".)
    Rust: `serde_json::from_slice(&bytes)` for JSON; `std::str::from_utf8(&bytes)` for strict text.
12. Every method of a repository (and data providers) is asynchronous, `Future` or `Stream`, even if sync today.
    Rust: Applies as-is (`async fn`).

## Errors
Each bullet is one rule.

- **Do not catch what you cannot handle.** Errors a repository cannot act on go up to the controller whose `handle` reports to the observer: no `try`/`catch`, or a `catch` that does its part (close a resource, log) then `rethrow`s.
  Rust: just `?`; only `map_err`/`inspect_err` (log) where there is something to do.
- **`rethrow`, not `throw error`**: `rethrow` keeps the original stack trace; `throw e` starts a new one at that line.
  Rust: `?` preserves the cause chain; do not `.to_string()` an error into a new one (that loses the source). Rust errors carry no backtrace by default: capture at creation with `anyhow` (backtrace via `RUST_BACKTRACE`) or `std::backtrace::Backtrace` in the error struct at the boundary.
- **Translate at the boundary, only there.** The project's `ApiClient` already turns every transport failure into `APIClientException` (see dependencies.md "HTTP clients"); these pass on as they are, nothing re-wraps them into generic app exceptions. The data provider is the only place reading the server's codes: on `APIClientException$Client` (4xx), or `APIClientException$Authorization` where the code is an answer (401 with `invalid_credentials` on sign-in, a request sent without a token), it reads `error.data` with a map pattern and throws the app's exception. User-actionable failures (wrong password, used coupon) = subtype of `ExpectedException` (`expected_exception.dart` in `docs/rules/controllers.md`): controller shows it, does not report it. Unknown code or no body: rethrown, keeps its type, is reported. A local query that found no row throws the feature's `NotFoundException`. Keep the original stack with `Error.throwWithStackTrace`:
  ```dart
  try { await _client.post('/users', body: <String, Object?>{'email': email}); }
  on APIClientException$Client catch (error, stackTrace) {
    if (error.data case {'code': 'email_taken'}) {
      Error.throwWithStackTrace(const RejectedException(code: 'email_taken'), stackTrace);
    }
    rethrow; // another code, another 4xx, no body: reported as it is
  }
  ```
  Rust: `match client.post(...).await { Err(ApiError::Client { data: Some(body), .. }) if body["code"] == "email_taken" => Err(RepoError::Rejected{code:"email_taken".into(), source: Some(err)}), Err(e) => Err(e.into()), Ok(r) => ... }`; the original error is kept as `#[source]` so the chain survives (the Rust analogue of `throwWithStackTrace`). `NotFound` = `Err(RepoError::NotFound)` (or `rusqlite::Error::QueryReturnedNoRows` mapped at the boundary).
- **Throw; do not return a `Result`.** Repos and data providers throw; never `Result`, `Either` (`dartz`, `fpdart`) or `DataOrException`. SDK and every package throw, so a result type adds a second mechanism: every boundary wraps, every caller unwraps, controller still catches what nobody wrapped. Dart stack trace is not part of the exception, so a union holding only the error loses it. (A sealed `Result` + exhaustive `switch` works in Dart 3; rules still keep one mechanism: exceptions that leave the controller's action body and reach the observer and the action's `error:` callback, which sets the `error` state; see "Expected and unexpected errors" in `docs/rules/controllers.md`.)
  Rust: Flutter/Dart-only rule, reasons invert in Rust (std and every crate return `Result`). Keep the spirit "one mechanism": `Result<T, E>` everywhere, `?` propagation, no panics for expected failures, no second `Either`. Controller = the single place that matches the error and sets the state.
- **Never swallow.** Empty `catch`, `catch` returning `null`/`[]`/default, and `.ignore()` on a future all hide the failure. Return a default only when it is the answer (an optional file that is missing), with a comment.
  Rust: no `let _ = ...`, `.ok()`, `unwrap_or_default()` on fallible I/O; if a default is the answer, `match` the specific `ErrorKind::NotFound` and comment. clippy `let_underscore_must_use`/`let_underscore_future` can help (verify enabled lints).
- **`unawaited` is not `.ignore()`.** `unawaited(f)` only marks not-waiting as deliberate (and satisfies the `unawaited_futures` lint, which the project template leaves off); at run time a failure is an uncaught error that goes to the zone handler (`PlatformDispatcher.instance.onError`) and is reported. `f.ignore()` marks the error handled and drops it. Use `.ignore()` only on a future that cannot fail with anything worth knowing: a controller method (its `handle` reports its own errors) or a body that catches everything. A fire-and-forget write whose failure matters (cache write) is awaited or gets a `catchError` that logs. Checked: inside `runZonedGuarded` a failing `unawaited` future reaches the handler, an `.ignore()`d one does not.
  Rust: `tokio::spawn` detaches; a dropped `JoinHandle` hides both the `Result` and a panic. Always wrap the spawned body so errors are logged (`tracing::error!`) or keep handles in a `tokio_util::task::TaskTracker`/`JoinSet` and join at shutdown. Clippy `let_underscore_future` flags forgotten futures.
- **Context beside the error, never secrets.** Put the path, status code, backend error code into the exception's fields and `toString()` or the report next to the error and trace. Do not rebuild the trace to carry it (`StackTrace.fromString('$trace\nHeaders: ...')`). Headers, tokens, passwords, request bodies with personal data never go into an exception, message or trace (see `docs/rules/security.md`).
  Rust: struct fields on the error variant + `#[error("... {status} {path}")]`; never `{:?}` a request/headers. For secrets use `secrecy` 0.10.3 (updated 2024-10-09, >12 months old, stable/feature-complete; flag) so `Debug` redacts, or hand-written `Debug`.
- **Catch what you mean**: `on APIClientException$Client`, `on FormatException`, not a bare `catch` around a whole method; controller `handle` is the one place that catches everything.
  Rust: match on specific enum variants; the controller task is the only catch-all.
- **Report with `ErrorUtil`, nothing else.** A project with `ErrorUtil` reports through it; a project with another reporter keeps it and follows the same split; a new project starts with the pipeline. A `catch` that swallows on purpose reports with `ErrorUtil.logError(error, stackTrace, hint: ...)` (see "Reporting an error" in `docs/rules/controllers.md`). `print`, `debugPrint`, `developer.log` are not used for errors. The data layer marks expected kinds by throwing `ExpectedException`; the network, timeouts and denied access are expected by type (`isExpectedFailure`) and go to the log only. A step that must not fail the caller (cleaning a file, a cache) catches `FileSystemException` or the type it means, reports through `l.w` or `ErrorUtil`, and goes on.
  Rust: `tracing` 0.1.44 (updated 2025-12-18, inside the 12-month window by a week; maintained) + `tracing-subscriber` 0.3.23; `tracing::error!`/`warn!` is a global facade like `ErrorUtil`. No `println!`/`eprintln!`/`dbg!` for errors. `isExpectedFailure` -> `fn is_expected(&AppError) -> bool` choosing `warn!` vs `error!`/Sentry capture. Crash reporting: `sentry` 0.49.6 (updated 2026-11-16) if wanted.
- **No `try`/`finally` without an `on Object catch`** (outside controllers, which have no `try`/`finally`; `handle(error:, done:)` does that part). Write `try { ... } on Object catch (error, stackTrace) { ...; rethrow; } finally { ... }`. A bare `try`/`finally` hides what happens to the error; `return` in `finally` drops the error, a `throw` (or failing cleanup call) in `finally` replaces it. Keep `finally` to cleanup that cannot throw; never `return` from it.
  Rust: no `finally`; cleanup is RAII `Drop` (cannot fail/return values, so it satisfies the rule by construction) or explicit `async` shutdown. Never `panic!` in `Drop`. For ad-hoc scope cleanup `scopeguard` 1.2.0 (2023-07-17, >12 months, but stable and ubiquitous at 1.27 billion downloads; flag) or a small hand-rolled guard.

### A type for each failure the app acts on
- When code above the data layer does something particular for one failure (offers a top-up, clears the coupon field, sends to sign-in), the data provider that sees it throws a type named after it: `InsufficientFundsException`, `CouponAlreadyUsedException`, `NotFoundException` (query found no row). Nothing above compares strings/status codes.
- A failure needing only a message stays generic: for a code the provider knows, a `RejectedException` (an `ExpectedException`) with the backend's code and message, which `errorText` turns into a sentence (see "Error messages" in `docs/rules/localization.md`). A failure nobody can act on (500, failed parse, unknown code) passes on unchanged and untyped, and a lost connection as the client's `APIClientException$Network`: none is an `ExpectedException`, so all are reported.
- A feature's types form a `sealed class ... extends ExpectedException` with `final class` subtypes and `const` constructors: exhaustive `switch`; a new type is a compile error where unhandled. They are `Exception`s, not `Error`s (an `Error` means a bug). (`ExpectedException` is a `base` class: subtype `extends` it and is itself `base`, `final` or `sealed`.)
- They carry what the app needs (the coupon used), never a transport type (`APIClientException`, `APIClientResponse`), nothing secret.
- The provider maps the backend's code with `Error.throwWithStackTrace` (report still points at the request) and `rethrow`s every unknown code: never swallowed, never guessed. A map pattern matches only when every key it names is present: read an optional `message` in a pattern of its own, or `{'code': ..., 'message': ...}` misses a body without a message. See `payments_data_provider.dart` and "Testing the data layer" in `docs/rules/testing.md`.
Rust: `#[derive(thiserror::Error, Debug)] enum PaymentError { #[error("insufficient funds")] InsufficientFunds, #[error("coupon already used: {coupon}")] CouponAlreadyUsed{coupon: String}, ... }` (enum = sealed family; exhaustive `match`, adding a variant breaks unhandled matches unless `_ =>` is used: avoid wildcard arms; do not mark `#[non_exhaustive]` inside the workspace). Wrap in the feature error: `enum RepoError { Payment(#[from] PaymentError), Rejected{code, message}, Api(#[from] ApiError), NotFound }`. `is_expected()` answers "expected". `thiserror` 2.0.21 (2026-09-23). Use `anyhow` 1.0.105 only in app glue/`main`, not in library crates (callers can't match on it). Optional-key matching: deserialize the error body into `struct ErrBody { code: Option<String>, message: Option<String> }` (both optional) rather than matching a map.

## Releasing resources
A `dispose` releasing several things (stream subscription, socket, process, database) must release ALL even if one fails, and must not hang on one that never answers:
- Each step gets its own `try`/`on Object catch` so a failing step does not skip the rest.
- An async step gets a timeout (`.timeout(...)`).
- A failure goes to a callback or the log, never silence.
- Independent steps may run together (`Future.wait`, safe here because each catches its own error; see "Waiting for several futures" in `docs/rules/dart.md`); steps that must run in order run one after another, or through one `Mutex` (`control`'s `Mutex().synchronize`) when several disposers share them.
- An object owning native memory (`ui.Image`, `Picture`, FFI image/handle) is disposed right after use in the `finally` of the `try` that uses it; do not rely on a finalizer (`Finalizer` docs: "no promises" the callback is ever called; on web a package may have none).
- Template `disposeAll(Map<String, FutureOr<void> Function()> steps, {Duration timeout = const Duration(seconds: 5), void Function(String step, Object error, StackTrace stackTrace)? onError})`: loops in order, `await Future<void>.sync(step).timeout(timeout)`, on error calls `(onError ?? _log)(name, error, stackTrace)` where `_log` hands to `Zone.current.handleUncaughtError`. Usage: `dispose() => disposeAll({'Cancel the subscription': ..., 'Close the socket': ..., 'Kill the agent process': ...})`.
Rust: Rust owns memory by RAII, so native-handle disposal is automatic via `Drop` (the "do not rely on a finalizer" rule is moot: `Drop` is deterministic). Async cleanup cannot run in `Drop`: use an explicit `async fn shutdown(self)` / `Disposer` that wraps each step in `tokio::time::timeout(step_timeout, step)` and logs failures with `tracing::warn!`; independent steps via `futures::future::join_all` (never `try_join_all`, which short-circuits). `Mutex().synchronize` -> `tokio::sync::Mutex`.

### Release in reverse order
- What is created first is released last (cancel a subscription before the socket closes, close the socket before its client). Listing steps by hand drifts from creation order. `Disposer` (`disposer.dart`) keeps them together: register each step with `defer` right after creating the resource; `dispose` runs them last-first, each even if another fails or hangs.
- Example `ChatSession`: constructor `_disposer.defer('Close the client', _client.close)`; `connect` registers `'Close the socket'` and `'Cancel the subscription'` right after creating each; `dispose() => _disposer.dispose()`.
- In a `State`, `dispose()` is sync: dispose controllers/notifiers directly; start async steps unawaited (`unawaited(_disposer.dispose())`). A mixin on `State` keeping a list of cleanup functions must run it backwards, report each failure with its trace, and type the steps (`FutureOr<void> Function()`), not `Function`.
- A chain of closures (`dispose = () { try { fn(); } finally { previous(); } }`) gets order right but loses errors (a later `finally` throw replaces the first), has no timeout, a mixin ignoring `defer` after disposal leaks what an `await` created too late, and the chain lives in a variable every registration replaces so it cannot be handed out: `addListener(dispose)` stores the chain as of then, `removeListener(dispose)` passes a different closure and removes nothing (checked). `Disposer` reports every failure, times out a hanging step, runs a late `defer` at once; `disposer.dispose` is a method tear-off, equal every time it is read (checked), so safe to pass and remove.
- `Disposer` API (`disposer.dart`): `final class Disposer({Duration timeout = 5s, void Function(String step, Object error, StackTrace)? onError})`; `bool get isDisposed`; `void defer(String name, FutureOr<void> Function() step)` (after dispose, runs the step at once); `Future<void> dispose()` (idempotent: `_disposed ??= _disposeAll()`, runs `_steps.reversed`, each via `_run` with `.timeout(timeout)`; errors to `onError`, default zone handler).
Rust: Free for plain RAII: locals drop in reverse declaration order (struct fields drop in declaration order, so declare the socket before its subscription, or reverse accordingly). For ASYNC cleanup implement the same `Disposer` type: `struct Disposer { steps: Vec<(String, Box<dyn FnOnce() -> BoxFuture<'static, anyhow::Result<()>> + Send>)>, timeout: Duration, disposed: bool }` with `defer`, idempotent `dispose().await` iterating `.drain(..).rev()` and `tokio::time::timeout`. `late defer after dispose runs at once` -> check `disposed` flag in `defer` and spawn. Prefer `tokio_util::task::TaskTracker` + `CancellationToken` for tasks. No crate required.

### Cancelling a multi-step operation
Operation the user can cancel (import, sync, upload in steps) owns ONE `Disposer` and takes a `CancellationToken` from its caller (`cancellable_import.dart`):
- Each undo step registered with `defer` right after its resource exists.
- A cancel disposes at once (`token.whenCancelled.then(...)`): a step waiting on an open resource (stream of rows, socket) then ends instead of running to its end. A resource that finishes opening after the cancel is released by the late `defer`, which runs at once.
- After every `await`, check `token.isCancelled` and return.
- An error following a cancel comes from the released resources: return cancelled, report no failure.
- A step that only undoes a failure (a transaction's `rollback`) checks a flag it closes over, set once the commit succeeded: disposing after success runs every other step and never rolls back a committed transaction.
- The point of no return is explicit: check the token right before the commit and set a flag there; a cancel after it changes nothing, so it cannot roll back a commit in progress.
- The token is a `Completer<void>`, not a `ChangeNotifier`: nothing below controllers imports Flutter, no listener to remove, a second `cancel()` does nothing.
- Tests: success commits, nothing rolled back, source closed; cancel while rows arrive rolls back and closes the source once (even cancelled twice); cancel during `connect` closes the late source at once and never begins a transaction; cancel during commit changes nothing; failing insert rolls back and the error reaches the caller.
- Template: `CancellationToken` (`isCancelled`, `whenCancelled`, idempotent `cancel()`), `IImportSource { Stream<Map<String,Object?>> rows(); Future<void> close(); }`, `IImportTransaction { insert(row); commit(); rollback(); }`, `Future<bool> importRows({required connect, required begin, required token})` returning `true` on commit, `false` if cancelled before commit; `committing` flag, `committed` flag, `on Object { if (token.isCancelled && !committing) return false; rethrow; } finally { await disposer.dispose(); }`.
Rust: `tokio_util::sync::CancellationToken` (`cancel()` idempotent, `is_cancelled()`, `cancelled().await`, `child_token()`, `drop_guard()`), tokio-util 0.7.20 (2026-10-09). Use `tokio::select! { _ = token.cancelled() => ..., r = work => ... }`; cancel-safety replaces most of the manual `isCancelled` checks, but keep the explicit "point of no return" before commit (do the commit outside the select). Transaction rollback-on-drop is built in (`rusqlite::Transaction` and `sqlx::Transaction` roll back on drop unless committed), which replaces the `committed` flag. Likely low relevance to NoSleep (no multi-step imports), except cancel-in-flight on navigation/refresh (cancel previous feed load when sort mode changes).

## Stream-returning methods in repositories
A method returning `Stream<T>` must guarantee eventual close; never return a bare `StreamController.stream` without a close path (leaks).
- **Pattern 1 `onListen`/`onCancel`** (lazy, resource-safe): code runs only when someone listens; resources released on cancel. Template: `controller..onListen = () { if (!controller.isClosed) controller.add(...); }..onCancel = () { if (!controller.isClosed) controller.close(); }`. Add a mutex or boolean flag so `close()` is never called while `onListen` still executes and any loop inside `onListen` breaks when cancelled (see `countdown` in `example_stream_repository.dart`).
- **Pattern 2 `async Future` wrapper** (simpler): whole emission logic in an async closure; `try { controller.add(r); } on Object catch (e, s) { controller.addError(e, s); } finally { controller.close(); }` inside `Future(() async {...}).ignore()`. The body may also sit inside `onListen`.
- **One-shot helpers**: prefer built-ins: `Stream.value(r)`, `Stream.fromFuture(future)`, `Stream.fromFutures([f1, f2])`.
- **Rule**: every `Stream`-returning repository method uses one of these patterns; a `StreamController` with no guaranteed `close()` is always wrong; also cancel every subscription you create (`StreamSubscription.cancel()` in `dispose`). Template with all three: `example_stream_repository.dart` (`countdown(from, {step})` pattern 1 with `cancelled` flag; `lines(read)` pattern 2; `single(value)`/`singleLater(future)` helpers).
Rust: Streams are lazy: no work until polled (equals Pattern 1), and dropping the stream cancels it (equals `onCancel`), so "always closes" is structural. Use `async_stream::stream!` (0.3.6, 2024-10-01, >12 months but official tokio-rs and complete; flag) or `futures::stream::unfold`/`try_unfold`, `futures::stream::once`/`iter` (one-shot helpers = `Stream.value`/`fromFuture`/`fromFutures`), or `tokio_stream::wrappers::ReceiverStream` (tokio-stream 0.1.19, 2026-07-22) fed by a spawned task that is aborted on drop (`AbortOnDropHandle`) if a channel is unavoidable. Return `impl Stream<Item = Result<T, E>> + Send` or `BoxStream<'static, Result<T, E>>` (futures). Errors are items (`Result`), the stream continues, matching "errors reach the listener, the stream goes on". Cancel every spawned subscription task on drop.

### No state in a repository
- A `StreamController` kept in a repository field is state like a mutable list or offset: the repository stops being a way to reach a source and becomes an owner of data with a lifetime. Problems: contents depend on previous use (second screen, a reusing test, a signed-out user gets previous events or a closed controller); needs a `dispose` and nobody knows when (several controllers share a repository); controllers syncing through it race (order of events decides which state wins).
- So changing data is owned by the store (DB/server) or by a controller, never by a repository: **data in a DB**: the repository returns the DB's own stream (`select(...).watch()`), fresh for every listener, closing on cancel. **App state several features read** (settings, session): an app-wide controller in `Dependencies` owns and publishes it; a repository only loads and saves. **A `StreamController` the repository must push to** (shared event source): create it outside with its owner's lifetime and pass it through the constructor.
Rust: Applies as-is: no `Mutex<Vec<..>>`/`broadcast::Sender` fields in a repository. Gap: rusqlite/sqlx have no query `.watch()`. Closest: the `database` crate owns a `tokio::sync::broadcast::Sender<TableChange>` fed by rusqlite's update hook (`rusqlite` feature `hooks`, version 0.44.0) or by the database wrapper after each own write; repositories build `watch_x()` as `BroadcastStream`/`async-stream` that re-queries on each change. The broadcast sender lives in the DB object ("owner outside, passed through the constructor"), not in the repository. For NoSleep (read-mostly) this may be unnecessary: reload after write. App state: `tokio::sync::watch::Sender<Settings>` owned by an app-wide controller.

### Choosing a transport
- **HTTP requests** for almost everything (one action, one answer, retried when safe; see "HTTP middleware").
- **Polling / long polling** when updates are rare and a few seconds' delay is fine.
- **SSE** when the server pushes (feed, status, build log): one long HTTP response from server, plain HTTP requests from the client with their answers as acknowledgement.
- **WebSocket** when both sides talk often and fast (chat with typing indicators, game, shared editor); needs ids for calls, heartbeat, reconnection and resync, and a server keeping connections.
- A slow operation (export, report) does not hold a request open: server answers at once with an operation id; app polls or gets the result over SSE.
Rust: Applies as-is. NoSleep uses plain HTTP GET against Reddit JSON; optional polling for new posts. SSE/WebSocket are not needed.

### Long-lived connections (WebSocket, SSE)
A repository method may open a connection and return events as a stream if the stream owns the connection: connects on `listen`, reconnects while someone listens, disconnects on `cancel`; whoever listens owns its lifetime. `story_repository.dart` uses a `reconnecting` helper:
- Waits longer after each failure (1 s, 2 s, 4 s, up to 30 s) and restarts at 1 s after an event so a down server is not hammered.
- Errors reach the listener (which can show them) and the stream goes on.
- `onReconnected` runs after every reconnection: fetch what was missed (messages after the last id in the DB) or the app loses them silently.
- Reads the token on every connection (may have been refreshed).
- A cancelled stream leaves no timer or open connection.
When several places need the same connection (controller, error banner, a widget reacting to one event), do not open it per listener: the widget owning the feature opens it in `initState`, maps it to feature models, shares it (a broadcast `StreamController` in a small session object), passes the stream (or the whole session for a two-way socket) to the controller's constructor, closes it in `dispose`; the connection lives exactly as long as the screen.
A two-way connection (WebSocket) needs three things the transport does not give:
- **Answers to calls**: every command carries an id; server answers with result or error for that id; `rpc_connection.dart` keeps a `Completer` per id, fails after a timeout, fails every waiting call when the connection closes. UI acts on the answer (clear the message field after the server accepted, not when sent; show the error otherwise). Only what may be lost goes without an answer ("typing").
- **A heartbeat**: a dead connection can look open for minutes; server pings every few seconds and client answers (or reverse); no message for 2-3 periods = gone: close and reconnect.
- **Resync after reconnect**: server may have forgotten the client (room, subscription): join again and fetch what changed (`onReconnected` in `story_repository.dart`).
- No `Mutex` around sending: Dart runs one event at a time and `WebSocket.add` is synchronous.
- A raw `Socket` is a stream of bytes, not messages (one event may hold half a message or three): frame messages (one JSON per line with `LineSplitter`, or a length prefix) before decoding; per-chunk decoding works on localhost, fails on a real network.
- Polling sends the next request only after the previous finished: a loop with a delay inside a stream (Pattern 1), NOT `Timer.periodic` with an `async` callback (starts a new request every period while the last still waits). Long polling (server holds the request) asks again at once after an answer, waits after an error, longer each time (no full-speed retry spin when offline/server down); client timeout a little longer than the server's; send the id of the last message received so nothing is lost between requests.
- Patches to a value (full snapshot first, then deltas) are applied where the value is held: in the controller owning the state, or in the client's middleware when every caller wants whole values.
Rust: Not needed for NoSleep unless live updates are wanted; if so: reconnect-with-backoff helper over `async_stream` + `backon` 1.7.0 (updated 2026-12-02; maintained) or hand-rolled doubling delay (the template is ~30 lines); `backoff` 0.4.0 (2021-12-14) is unmaintained: do NOT use. SSE: `eventsource-client` 0.18.2 (2026-11-16, maintained, built-in reconnect) over `reqwest-eventsource` 0.6.0 (2024-03-29) and `eventsource-stream` 0.2.3 (2022-02-17), both stale >12 months; `sse-stream` 0.3.0 (2026-09-18) is another maintained option. WebSocket: `tokio-tungstenite` 0.30.0 (2026-07-11); browser/wasm: `tokio-tungstenite-wasm` 0.10.0 or `gloo-net` 0.8.0. JSON-RPC 2.0 with ids/timeouts: `jsonrpsee` 0.26.2, or hand-roll `HashMap<u64, oneshot::Sender<..>>` + `tokio::time::timeout` (matches the template). Framing: `tokio_util::codec::LinesCodec`/`LengthDelimitedCodec` (tokio-util). Polling loop: `tokio::time::interval` with `MissedTickBehavior::Delay`, awaiting each request inside the loop body (never spawn per tick). The "no Mutex around sending" rule: with tokio, send via an mpsc channel to a writer task.

### Mistakes with streams
- A `try`/`catch` around building a stream catches nothing: `snapshots().map(...)` only builds it; its errors arrive later via the stream. Handle in `listen(onError: ...)` or `handleError`.
- `asBroadcastStream()` subscribes to the source on the first listener and stays subscribed after the last cancels (a Firestore listener or socket stays open for good). A method returning a new stream per call needs no broadcast; when one is needed, use a broadcast `StreamController` with a clear owner.
- Listening twice to a single-subscription stream throws. Each call of a method like `events()` returns a new stream, so each listener calls the method.
Rust: Errors are `Result` items in the stream, so handled where consumed (`while let Some(item) = s.next().await`). A Rust stream is single-consumer by ownership (cannot be listened twice: moved), and `tokio::sync::broadcast` is the multi-consumer type (owner = whoever holds the `Sender`). Dropping the last `broadcast::Receiver` does not keep a source subscribed (no `asBroadcastStream` leak) unless a task keeps feeding the `Sender`: tie that task to an `AbortOnDropHandle`.

## Decoding response bodies
`ApiClient` decodes JSON from bytes as UTF-8 itself (see dependencies.md). Code reading `package:http` directly (download, non-JSON endpoint) decodes text itself, UTF-8 unless the API says otherwise:
- `package:http` `Response.body` takes the charset from `Content-Type`; without one it uses UTF-8 only for `application/json`; for `text/plain`, `text/html` or a missing header it falls back to latin1 (`Привет` becomes `ÐÑÐ¸Ð²ÐµÑ`; checked with http 1.6.0; `charset=utf-8` decodes correctly). Use `utf8.decode(response.bodyBytes)`.
- JSON bytes to objects in one pass: `utf8.decoder.fuse(json.decoder).convert(bytes)` (VM dedicated `_JsonUtf8Decoder`, no intermediate `String`); `decode` in `patterns.dart` (`docs/rules/dart.md`) uses it.
- Dio's default transformer (dio 5.11.1) decodes JSON the same way strictly, other text with `allowMalformed: true` (broken bytes become U+FFFD silently). Where text must be valid request `ResponseType.bytes` and `utf8.decode` (throws `FormatException`).
- See "Strings and text length" in `docs/rules/dart.md` for counting and cutting text.
Rust: Rust `String`/`&str` are always UTF-8; decode explicitly: `let bytes = resp.bytes().await?; serde_json::from_slice::<T>(&bytes)` (strict UTF-8 JSON, one pass, `serde_json` 1.0.157) or `std::str::from_utf8(&bytes)?` for strict text. `reqwest::Response::text()`/`text_with_charset` honour `Content-Type` charset and (to my knowledge) decode lossily (replacement characters) and default to UTF-8: verify against the reqwest 0.13.5 docs before relying on it; use `bytes()` + strict decode where text must be valid. `Response::json::<T>()` is the one-pass JSON path. Text length/counting: use `unicode-segmentation` (graphemes) rather than `len()` (bytes) or `chars().count()` (not verified on crates.io; verify before adding).

## Local storage
SQLite via `drift` for anything beyond a few settings; `shared_preferences` for a handful of small values (a flag, the last selected tab). Key-value stores as Dart collections (`hive`, `isar`, `get_storage`) are the wrong tool because:
- **No migrations**: changing a model breaks data on devices; only safe move is wiping the store each release. Drift has versioned migrations with tests (see "Drift migration").
- **No transactions**: two writes that must succeed together cannot be atomic.
- **No queries**: no indexes, joins, relations, views, triggers, JSON functions; anything beyond lookup by key is a hand-written scan.
- **Memory and isolates**: boxes live in memory and are not safe to open from several isolates; SQLite handles both.
- **Reliability and tooling**: SQLite is among the most tested software, is on every phone/browser, opens in DB Browser for SQLite/DBeaver/DataGrip so QA can look inside; a corrupted Dart store has no recovery path.
- **Maintenance**: original `hive` (2.2.3, 2022) and `isar` (3.1.0, 2023) have had no release for years; check pub.dev before using a fork.
- **Tests**: drift opens an in-memory DB (`NativeDatabase.memory()`), so a test touches no disk.
Rust: Same decision in Rust: SQLite is the default local store. Recommendation: `rusqlite` 0.44.0 (updated 2026-12-10, 186M downloads; features `bundled`, `hooks`, `blob`, `backup`; `ffi-sqlite-wasm-rs` for wasm) + `rusqlite_migration` 2.9.0 (2026-11-23), wrapped by `tokio-rusqlite` 0.10.0 for async; OR `sqlx` 0.9.1 (2026-11-18; async-native, compile-time-checked queries, built-in `sqlx::migrate!`) which fits the "everything async" rule most directly. `diesel` 2.4.1 + `diesel_migrations` 2.4.0 (sync, DSL) and `sea-orm` 2.0.4 + `sea-orm-migration` 2.0.4 are heavier ORMs than a read-mostly cache needs. Avoid embedded KV stores that lack migrations/transactions/queries. In-memory test DB: `rusqlite::Connection::open_in_memory()` / `sqlite::memory:` for sqlx. For a tiny NoSleep cache (feed pages, read state, saved posts) rusqlite is the lightest. Web target caveat: native SQLite does not run on wasm32-unknown-unknown without `sqlite-wasm-rs` 0.7.0 (2026-12-02; the rusqlite `ffi-sqlite-wasm-rs` feature) and OPFS; platform decision pending (open question).

### Preference entries
Declare every `shared_preferences` value ONCE as an entry owning its key and encoding (`preferences_entry.dart`) instead of string keys spread around: key cannot differ between write and read; each type gets one place to encode.
- `PreferencesEntry<T extends Object>(preferences: SharedPreferencesAsync, key, encode: String Function(T), decode: T? Function(String stored))` with `read()` (returns `null` when none or `decode` no longer understands it), `write(value)`, `remove()`; `enumEntry<E extends Enum>(preferences, key, values)` stores `.name`, decodes via `values.asNameMap()`.
- Example `IThemeDataProvider` / `ThemeDataProviderLocal` with `theme.seed_color` (stored via `color.toARGB32().toString()`, decoded `int.tryParse` -> `Color`) and `theme.mode` (enum entry).
- Store an enum by `.name`, read with `values.asNameMap()[stored]` (`toString()` also stores the type's name; `values.firstWhere(...)` without `orElse` throws on a value from an older version).
- Store a `Color` with `toARGB32()`; `Color.value` is deprecated.
- Use `SharedPreferencesAsync` (or `SharedPreferencesWithCache`); the old `SharedPreferences` singleton is legacy.
- Tokens do not go here: see "Storing tokens" in `docs/rules/security.md`.
Rust: `struct Setting<T> { key: &'static str, encode: fn(&T)->String, decode: fn(&str)->Option<T> }` over a `SettingsStore` trait (`get/set/remove`), backed by a SQLite `settings(key TEXT PRIMARY KEY, value TEXT)` table (same DB, transactional, migratable) or a `toml` 1.2.3 / `serde_json` file in the OS config dir (`dirs` 7.0.0, updated 2026-09-05, or `directories` 6.0.0 updated 2025-01-12, >12 months, stable; `etcetera` 0.11.0 is another). Enums: `#[serde(rename_all = "snake_case")]` and unknown stored value -> `None` (not panic), same as `asNameMap`. Colors: store `u32` ARGB. Tokens: `keyring` 4.2.0 (2026-08-29). Web: `localStorage` via the toolkit/`web-sys` (open question).

### Searching text
SQLite `lower()`, `upper()`, `LIKE`, `COLLATE NOCASE` fold case only for ASCII (`'Газированная вода' LIKE '%газ%'` is false). Do not fix with SQL string functions; store a normalized copy:
- Add a search column (`name_search`) filled in Dart whenever the row is written: trim, collapse repeated spaces, drop characters that never matter, `toLowerCase()` (Dart folds Cyrillic and other scripts correctly); check the resulting length.
- Normalize the query with the same function, then compare plainly: `filter.nameSearch.like('%$query%')`. Drift's `like` uses the pattern as given: `%` is yours to add and a user-typed `%` or `_` is a wildcard unless escaped.
- Index the search column; `COLLATE NOCASE` on an index suffices only for ASCII-only values (emails, codes).
- For real FTS (words, prefixes, ranking) use an FTS5 table: default `unicode61` tokenizer folds case beyond ASCII.
Rust: Same SQLite limitation applies. Rust's `str::to_lowercase()` is Unicode-aware, so keep the same recipe: a `normalize(&str) -> String` function (trim, collapse whitespace, `to_lowercase`; add NFKC via `unicode-normalization` 0.1.26, 2026-10-16, if needed), applied on write and on the query; escape `%`, `_` with an `ESCAPE` clause; index the column. FTS5: SQLite built by rusqlite's `bundled` feature (libsqlite3-sys 0.41.0) - verify FTS5 is compiled in before depending on it. NoSleep "subreddit search" queries Reddit's own search API, so local search matters only for an offline cache or filtering loaded posts (in-memory: just `normalize` + `contains`).

### Files and blobs
Bytes (`Uint8List`) go into a drift `BlobColumn` (`BlobColumn get bytes => blob()();`):
- Many small files (thumbnails, avatars, cached responses): SQLite is as fast as the filesystem and often faster, about 35% for 10 KB blobs in SQLite's own measurements, about 20% less disk (https://www.sqlite.org/fasterthanfs.html), one file instead of one per blob.
- Large files (videos, big downloads) stay on disk with path and metadata in a table: not because SQLite cannot hold them, but a multi-GB DB is hard to back up, copy, shrink.
- `cached_network_image` works that way through `flutter_cache_manager`: metadata and relative paths in SQLite (`sqflite`), bytes in files; on web it does not cache at all (browser cache does).
- Read a blob only when shown: select metadata columns for lists, the blob for one row.
Rust: rusqlite `BLOB` columns (`Vec<u8>`/`&[u8]`; feature `blob` for incremental I/O); same policy: small thumbnails in SQLite, large files on disk with metadata rows; select metadata for lists, blob for one row. `cached_network_image` is Flutter-only; NoSleep (text-only r/nosleep) probably has few images (open question); if needed, GUI toolkit's image loader or a small disk cache keyed by URL hash.

## Drift migration
Only add a local table when the feature needs persistence. Never edit `*.g.dart` by hand.

### Steps (all inside `packages/database/`: `cd packages/database`)
1. Put the table class in `lib/src/<name>_table.dart`.
2. Add the table to `@DriftDatabase(tables: [...])` in `lib/src/database.dart`.
3. Bump `schemaVersion` by one.
4. Dump the new schema and regenerate the step helper: `dart run drift_dev schema dump lib/src/database.dart drift_schemas/` then `dart run drift_dev schema steps drift_schemas/ lib/src/database.steps.dart`.
5. Add the new step to the `stepByStep(...)` call in `migration`, e.g. `from1To2: (migrator, schema) async => migrator.create(schema.exampleTable)`.
6. Run `dart run build_runner build -d` (or `make generate` at root).
7. Cover the upgrade with a migration test opening the old schema and checking the data survives.

### Checks
- `onCreate` still calls `createAll()`; `onUpgrade` uses the generated `stepByStep`.
- A column added to an existing table has a default or is nullable.
- Repositories get the database through the constructor; widgets never touch it.
Rust (migration tooling mapping): Drift's pieces are (a) numbered schema versions, (b) per-step migrations, (c) dumped schema snapshots + generated step helpers, (d) upgrade tests from old snapshots. Rust equivalents:
- **`rusqlite_migration` 2.9.0** (best fit with rusqlite): ordered `Migrations::new(vec![M::up("..."), ...])` list = `from1To2` steps; version tracked in SQLite `user_version` (= `schemaVersion`); `to_latest(&mut conn)` on open; `Migrations::validate()` as a unit test against an in-memory DB; `from-directory` feature loads `.sql` files. Migration test: apply `to_version(n)`, insert rows, apply latest, assert data survives (replaces drift's schema-dump tests; no schema-snapshot generator exists, add a snapshot test of `sqlite_master` with `insta` 1.49.0 if wanted).
- **`sqlx` 0.9.1 `sqlx::migrate!`** (best fit if sqlx is chosen): numbered `migrations/NNNN_name.sql` files embedded at compile time, checksum-verified, `_sqlx_migrations` table; `sqlx::test` for tests.
- **`refinery` 0.10.0** (2026-10-02): driver-agnostic, versioned migrations embedded, works with rusqlite.
- `diesel_migrations` 2.4.0 / `sea-orm-migration` 2.0.4: only if diesel / sea-orm is adopted.
- "Bump `schemaVersion` by one" = append one migration; never edit a released migration. "A column added has a default or is nullable" = `ALTER TABLE ... ADD COLUMN ... DEFAULT x` (SQLite requires a default or NULL for added NOT NULL columns). "onCreate `createAll()`" = running all migrations on a fresh DB (`to_latest`). "Never edit `*.g.dart`" = N/A (no generated files, except sqlx `.sqlx/` offline data which is regenerated by `cargo sqlx prepare`, never hand-edited).
- Choice: with the likely read-mostly NoSleep cache, rusqlite + `rusqlite_migration` (+ `tokio-rusqlite`) is the lightest and closest to drift's explicit-steps model; choose sqlx if the team wants compile-time query checking and fully-async API. Both are fine; the final pick depends on whether the web target is kept (rusqlite has a wasm feature; sqlx-sqlite on wasm is not supported to my knowledge: verify).

## Examples (repositories.md)
- `preferences_entry.dart`: `PreferencesEntry<T>`, `enumEntry`, `IThemeDataProvider`/`ThemeDataProviderLocal` (details above). Rust: `Setting<T>` + `SettingsStore` trait.
- `payments_data_provider.dart`: `sealed class PaymentException extends ExpectedException`, `final class InsufficientFundsException`, `final class CouponAlreadyUsedException({required coupon})`, `Receipt({id, total})`, `abstract interface class IPaymentsDataProvider { Future<Receipt> pay({required String orderId, String? coupon}); }` documented: "Throws a PaymentException for a failure the app handles, a RejectedException for one the user only reads, passes every other one on"; `PaymentsDataProviderRemote` (const ctor, `required this._client: ApiClient`) POSTs `/payments` with body `{'order_id': orderId, 'coupon': ?coupon}` (null-aware element); on `APIClientException$Client` reads `error.data case {'code': final String code}` and an optional message in its own switch; `case 'insufficient_funds'` -> `Error.throwWithStackTrace(const InsufficientFundsException(), stackTrace)`; `case 'coupon_used' when coupon != null` -> `CouponAlreadyUsedException(coupon: coupon)`; `case 'order_closed' || 'card_declined'` -> `RejectedException(code: code, message: message)`; anything else `rethrow`; success parsed by `switch (response.body)` pattern `{'receipt': {'id': final String id, 'total': final int total}}` else `throw FormatException('Not a payment receipt', body)`. Rust: enum + `ErrBody{code: Option<String>, message: Option<String>}`; `#[derive(Deserialize)] struct ReceiptResponse{receipt: Receipt}` and a parse error mapped to `RepoError::Parse` (the `FormatException` analogue). Pattern reusable for NoSleep's GitHub issue POST (422/403 codes -> typed errors).
- `rpc_connection.dart`: `RpcException`, `RpcConnection({incoming: Stream<Map>, _send, timeout = 10s})` with `pushes` broadcast stream, `call(method, [params])` (id counter, `Completer` per id, error completes `RpcException`, timeout drops entry and throws `TimeoutException('No answer to "$method"', timeout)`; call after close fails `RpcException('The connection is closed')`), `notify(method, [params])` for lossy sends, `close()` cancels the subscription and fails all pending; messages follow JSON-RPC 2.0 (`id`+`error`, `id`+`result`, `method` = push). Rust: `HashMap<u64, oneshot::Sender<Result<Value, RpcError>>>` behind a `Mutex`, writer task, `tokio::time::timeout`, `jsonrpsee` as alternative. Not needed for NoSleep.
- `story_repository.dart`: `reconnecting<T>(connect, {delay = 1s, maxDelay = 30s, onReconnected})` (controller `onListen = open`, `onCancel` cancels retry timer + subscription + closes; doubles `wait` capped at `maxDelay`; resets `wait` on event; first connection does not call `onReconnected`; `connect()` throwing is added as an error and retried); `StoryEvent`, `typedef SseEvent = ({String event, Map<String, Object?> data})`, `IStoryRepository.events()`, `StoryRepositoryImpl({_connect, _token})` reading the token on every connection and mapping `(event: 'story', data: {'message': ...})` to `StoryEvent` via `expand`. Rust: `stream!` loop + `backon`/manual delay; `filter_map` for mapping.
- `example_stream_repository.dart`: three patterns (see above).

---------------------------------------------------------------------------------------------------

# PART 3: dependencies.md

## Rules (top-of-file list)

1. App-wide services live in `Dependencies` and are read with `DependenciesScope.of(context)`; a new service is a step of the app's initialization.
   Rust: `struct Dependencies` (all fields `Arc<dyn Trait>` or concrete `Arc<T>`), built by `initialize_dependencies()`, handed to the UI root; a toolkit-specific "scope" (context/app state) exposes it. Toolkit dependent.
2. A feature config widget creates its controllers in `initState`, builds repositories from `DependenciesScope`, disposes controllers in `dispose` and exposes itself through `XConfigInhWidget.of(context)` (`updateShouldNotify` returns `false`).
   Rust: a per-feature `XScope::new(&Dependencies)` that builds repos and controllers; `Drop` stops tasks; exposing = toolkit dependent.
3. Widgets get controllers from that scope, never from a repository.
   Rust: Applies as-is (crate boundary).
4. Code against `IFooRepository`; give dependencies to constructors, never create them inside a controller.
   Rust: `Arc<dyn FooRepository>` constructor params.
5. Pure DI, no service locator: no `GetIt.instance`, no global/static holder, no DI container (`injectable`); dependencies via constructor; widgets read only from `context`. (See "Pure DI, not a service locator".)
   Rust: no `static`/`OnceLock<Arc<..>>`/`lazy_static!` service holders, no DI frameworks (`shaku` etc.); manual wiring in one function. (A `tracing` global dispatcher is the sole accepted global, equal to `ErrorUtil`.)
6. One HTTP client, the project's `ApiClient` (`packages/api_client/`), created once at startup (base URL, middlewares), shared by every data provider; no Dio, no second wrapper, a second instance only for a real difference; returns decoded JSON and every failure as an `APIClientException`, never the transport's. (See "HTTP clients".)
   Rust: one `ApiClient` trait + `ReqwestApiClient` impl in `api_client` crate wrapping a single `reqwest::Client` (reqwest 0.13.5); errors as `ApiError`, never `reqwest::Error`.
7. At startup, the stored session (a local read) is awaited before the first frame; checking it with the server is started, not awaited. (See "Startup and creating dependencies".)
   Rust: Applies as-is (for NoSleep: load settings/theme before first frame; background-refresh the feed).
8. Constructors are synchronous, always: no "async factory" for a controller or repository; async work (loading, reading disk) is a method run after construction.
   Rust: `fn new(..) -> Self` sync; `async fn load(&self)`. Do not write `async fn new` for controllers/repositories (the rule explicitly allows rare static async builders only for things like opening resources in init steps).
9. A failed startup's "Retry" runs every step again: each attempt defers and allows the first frame once; a failing step first closes what earlier steps opened. (See "Retrying a failed startup".)
   Rust: `initialize()` is re-runnable and returns `Result<Dependencies, InitError>`; failure disposes what was opened (Disposer) before returning. First-frame deferral is Flutter-only.
10. A dialog does not see scopes inside the page that opened it: pass what it needs. (See "Global: `Dependencies` and `DependenciesScope`".)
    Rust: Flutter-tree-specific; in Rust explicit passing is the default. Toolkit dependent.

## Dependency injection

### Pure DI, not a service locator
Three things called "DI":
- **DI**: an object gets dependencies from outside, already built (constructor injection: `ExampleController({required IExampleRepository repository})`).
- **Service locator (SL)**: a registry (`get_it`) you register objects in and take out from anywhere; hides dependencies (constructor no longer says what is needed), any code reaches any service, tests must remember to register everything; a missing registration fails only when that code runs (`StateError: GetIt: Object/factory with type X is not registered inside GetIt`) whereas a missing constructor argument does not compile; registry is global to the isolate so tests share it: each must `await GetIt.I.reset()` in `tearDown`.
- **DI container**: registers classes and builds them, passing each its constructor dependencies in order (`injectable` over `get_it`): DI through a service locator, with codegen.
- This project uses **Pure DI** (Poor Man's DI): whole graph built by hand, in order, at startup, in the steps of `initialize_dependencies.dart`, handed down via constructors and `context`.
Rust: Pure DI is the Rust default and is compile-time safe (missing field = compile error). Keep it: `Dependencies` struct with all fields non-optional.

Sub-rules:
- A widget reads a dependency only through `context`: `DependenciesScope.of(context)` for app-wide, `XConfigInhWidget.of(context)` for a feature's controllers. Never a global variable/static field.
  Rust: Toolkit dependent: pass `Arc<Dependencies>` via the app struct/state/context API (iced: `App` struct; egui: `App` struct; Dioxus/Leptos: `use_context`; Slint: pass handles into callbacks; Tauri: managed `State<T>`, which is container-like but explicit). No statics.
- Reading an `InheritedWidget` is cheap: `dependOnInheritedWidgetOfExactType` and `getInheritedWidgetOfExactType` are O(1) hash lookups; `findAncestorWidgetOfExactType` walks the tree (O(depth)); never use it to find a scope.
  Rust: Flutter-only, no equivalent.
- A non-widget class gets everything through its constructor; never reaches for `context` or a locator.
  Rust: Applies as-is.
- Expose with your own scopes, not the `provider` package: a scope is a `StatefulWidget` owning what it exposes, a private `InheritedWidget` its `State` builds around the child, and static `of(context)` on the public widget. `of` reads with `getInheritedWidgetOfExactType` (no rebuild); offer `of(context, listen: true)` with `dependOnInheritedWidgetOfExactType` only where a change must rebuild the reader (`updateShouldNotify` returns `true` when changed).
  Rust: Flutter-only mechanism. Equivalent: the toolkit's context/signal system (Dioxus/Leptos `provide_context`), or app-owned state.
- A scope whose readers rebuild when a `Listenable` notifies = `InheritedNotifier` (what `provider` does for a `ChangeNotifier`, without the package).
  Rust: Flutter-only; analogue = a `watch::Receiver` subscription in the view layer / a signal.
- A scope with independent parts (settings: locale, theme mode) whose readers need one part = `InheritedModel<Aspect>` with `InheritedModel.inheritFrom<SettingsModel>(context, aspect: SettingsAspect.locale)` and `updateShouldNotifyDependent(oldWidget, aspects)`; a reader without an aspect rebuilds on every change; for one part of a `ChangeNotifier` use `select` (see "Rebuilding on one part of a notifier" in `docs/rules/widgets.md`).
  Rust: Flutter-only; analogue = fine-grained signals (Leptos/Dioxus/Slint properties) or separate `watch` channels for locale and theme so each reader subscribes to one.

### Global: `Dependencies` and `DependenciesScope`
App-wide services are created once at startup, held by a `Dependencies` object and exposed by `DependenciesScope` (template `dependencies.dart`).
- `class Dependencies { late final AppMetadata metadata; late final SharedPreferences sharedPreferences; late final AppDatabase database; late final ApiClient apiClient; late final InternetConnectionController internetConnectionController; ... final Disposer disposer = Disposer(); Widget inject({required Widget child, Key? key}) => DependenciesScope(dependencies: this, key: key, child: child); }`
- `class DependenciesScope extends InheritedWidget { const DependenciesScope({required this.dependencies, required super.child, super.key}); static Dependencies of(BuildContext context) => maybeOf(context) ?? _notFoundInheritedWidgetOfExactType(); updateShouldNotify => false; }` with `maybeOf` via `getInheritedWidgetOfExactType`, and `_notFoundInheritedWidgetOfExactType()` throwing `ArgumentError('DependenciesScope was not found in the widget tree. Wrap the app with Dependencies.inject(child: ...).')`.
- Provide once at the top: `dependencies.inject(child: MaterialApp(...))`; read anywhere: `final deps = DependenciesScope.of(context);`.
- A new app-wide service = a new `late` field + an initialization step creating it before the app runs; if the project has an `initialize_dependencies` file, add the step there.
- Where a scope goes decides who sees it: `DependenciesScope` and any app-wide scope needing nothing from `MaterialApp` goes ABOVE `MaterialApp`; a scope that reads `Theme`, `Localizations` or `Directionality` goes in `MaterialApp.builder` (they exist there, still above every navigator, so every page and dialog sees it).
- A scope inside a page (a feature's config widget) is NOT visible from a dialog/sheet opened from it (a dialog is a route of a navigator, a sibling of the page, not its child); true with the root navigator (the `showDialog` default) and with `useRootNavigator: false`: `XConfigInhWidget.of(dialogContext)` finds nothing or an outer scope of the same type. Pass the dialog what it needs (the deletion dialog takes its controller) or create the dialog's own config widget in the `builder` of `showDialog`.
- Lookups go by exact runtime type: `getInheritedWidgetOfExactType<BaseScope>()` does not find `SubScope extends BaseScope`; `Scope<int>` is found only as `Scope<int>`, never `Scope<num>`; the nearest scope of a type hides outer ones (which overrides a value for a subtree). So a scope's `of` names its own private `InheritedWidget` class, and scopes are not subclassed.
Rust: `Dependencies` -> an immutable struct of `Arc` handles (see freeze below); `inject` and scope placement are toolkit dependent. Rust type-safety makes the exact-type lookup pitfalls disappear when dependencies are passed as struct fields; with a context-API toolkit use distinct newtypes per context value.

### Startup and creating dependencies
- **Nothing created at startup throws or waits on the outside world.** Opening the database, reading preferences, building the API client: local, fast, reliable. Restoring the session is two steps: reading the stored tokens from Keychain/Keystore is local and the first screen depends on it (sign-in or home): AWAIT it, with a timeout inside, treat failure as signed out (`AuthSession.restore` in `docs/rules/security.md`). Checking the session with the server (profile, account still exists) calls the network: START it, never await.
  Rust: Applies as-is (`tokio::time::timeout` on keychain read; `tokio::spawn` for network checks with logged errors).
- **No lazy global dependencies "to save memory".** A controller/repository costs nearly nothing; create eagerly: simpler and fails early.
  Rust: Applies as-is: no `OnceLock`/`LazyLock` service statics; build eagerly in the init steps.
- **Riverpod and `get_it` are global variables too.** A top-level provider is a global variable wrapped in machinery that builds and keeps the repository in memory; `ProviderScope` does not change that. Dart's top-level/static variables are already lazy, so the wrapper buys nothing. A repository/client/data provider is a small class: create at startup, pass down. What lives with a screen (text controllers, state machine) is created in that screen's `initState`.
  Rust: Applies as-is; the same stance rules out `static` service holders and DI crates.
- **There are no async constructors.** Dart constructors/factories are synchronous, and so is creating a controller/repository. An `AsyncFactory` that `await`s before returning a controller is the wrong shape: build at once, let it load in a method (`fetchAll()`), `processing` -> `idle` with the data. A static `Future` method that builds an object is possible but controllers and repositories never need one.
  Rust: Applies as-is (no `async fn new` for controllers/repos).
- **A dependency a screen needs is passed in already built**, via constructor or `context`; never awaited while the user waits for the screen.
  Rust: Applies as-is.
- **Pass data through methods, not the constructor.** A controller needing the current user takes it as an argument (`load(user: user)`) rather than depending on a user repository or user object in its constructor. Fewer constructor dependencies = simpler class.
  Rust: Applies as-is (e.g. `load(&self, subreddit: &Subreddit, sort: Sort)`).
- **If a dependency really is asynchronous** (rare), wrap the subtree in a small widget that waits and shows a placeholder: `AsyncDependency<T>({required Future<T> dependency, required builder(BuildContext, T), loading = Center(child: CircularProgressIndicator())})` using `FutureBuilder`; create the `Future` once (a `State` field, not in `build`) or `FutureBuilder` restarts it on every rebuild; a future that can fail needs a `snapshot.hasError` branch or the placeholder stays forever.
  Rust: Toolkit dependent: model as an enum `Loading | Ready(T) | Failed(E)` in app state with an error branch (same "never stuck forever" rule).

### Initialization steps
Startup = a list of named steps run in order, each filling part of `Dependencies`. Template (`initializationSteps: Map<String, InitializationStep>`): `'Shared preferences'` (`SharedPreferences.getInstance()`), `'Database'` (`Config.inMemoryDatabase ? AppDatabase.memory() : AppDatabase()` then `d.disposer.defer('Close the database', d.database.close)` "released if a later step fails"), `'API client'` (`ApiClientHttp(baseUrl: Config.apiUrl, middlewares: [...])` + `d.disposer.defer('Close the API client', d.apiClient.close)`), `'Authentication'` (`AuthenticationController(repository: AuthenticationRepositoryImpl(database:, apiClient:))`), `'Restore the session'` (`d.authenticationController.restore()`: Keychain/Keystore with timeout, AWAITED), `'Check the session'` (`d.authenticationController.refreshUser().ignore()`: network, started, never awaited, so a slow server never holds the splash), `'Settings'` (`SettingsController(repository: SettingsRepositoryImpl(database: d.database))` then `await d.settingsController.fetch()`: local and fast, first screen needs it). `main() => _start();` `_start` does `initializeApp(steps:)`, `runApp(dependencies.inject(child: const App()))`, and on `Object catch (error)` runs `InitializationFailedApp(error:, onRetry: _start)`.
- Steps are a map name -> function: order visible in one place, name goes to log/progress, a failed step says which one (`initialization.dart`).
- A new app-wide service is a new step, placed where what it needs already exists.
- First frame deferred (`deferFirstFrame`) until steps finish so the native splash stays instead of an empty frame; `allowFirstFrame` after the first `runApp` frame.
- Error handlers and `Controller.observer` are set before the first step, so a failing step is already reported.
- Work that may wait on the network (checking the session) is started and not awaited (`.ignore()`); what the first screen needs from local storage is awaited. Reading the stored session is such a local step: not awaiting it draws the first frame signed out and a signed-in user sees the sign-in page flash before home.
- The steps may fill a mutable holder only initialization sees (`$MutableDependencies` with plain fields) and end with `freeze()`, which returns the app's immutable `Dependencies` (an interface with final fields): nothing after startup can reassign a service, no `late` fields to read too early.
- Callbacks connect services created in different steps without making them depend on each other: the API client's authentication middleware reads the token and reports a 401 through closures, so it never imports the authentication controller. (See "Callbacks instead of references".)
Rust: Implement as `async fn initialize(steps: &[(&'static str, Step)], on_progress: impl Fn(u8, &str)) -> Result<Dependencies, InitError>` where `Step = Box<dyn for<'a> Fn(&'a mut MutableDependencies) -> BoxFuture<'a, anyhow::Result<()>>>` (or just sequential `?` calls inside one async fn with named `tracing` spans per step: simpler, order is equally visible). `MutableDependencies` has `Option<Arc<..>>` fields; `freeze(self) -> Result<Dependencies, MissingStep>` yields the immutable struct (or let the compiler enforce it: build `Dependencies` at the end from local variables, no holder needed; the "no late fields" benefit comes free in Rust). `disposer.defer` after each opening step; on failure `disposer.dispose().await` before returning the error (with the step name as context). Splash/first-frame deferral is Flutter-only (toolkit dependent: show a splash/loading view until `Dependencies` is ready). Error handlers (`std::panic::set_hook`, tracing subscriber) installed before the first step, once (`std::sync::Once`/`OnceLock`).

### Retrying a failed startup
"Retry" on `InitializationFailedApp` runs `initializeApp` from the start into a new `Dependencies`. Three things make a second attempt safe (`initialization.dart`; checked in a widget test: failing attempt then retry):
- **One `deferFirstFrame` and one `allowFirstFrame` per attempt**: `allowFirstFrame` asserts a deferral is pending, so deferring once before the first attempt and allowing in every attempt's `finally` throws an `AssertionError` in debug when the user taps Retry. A pair per attempt is fine even after the first frame was sent (deferring then has no effect).
- **A failed attempt closes what its earlier steps opened**: a step that opens something (DB, HTTP client, socket) registers its close with `d.disposer.defer(...)` right after creating it (`Disposer`, see repositories.md "Release in reverse order"); a failing step disposes them, last first, before the error goes on. Otherwise the retry opens a second DB on the same file; drift warns in debug that two instances on one executor race and can corrupt it.
- **Error handlers installed once**: `_catchErrors` keeps the previous `FlutterError.onError` and calls it; run twice it wraps its own handler and every error is reported twice.
Rust: Retry = call `initialize()` again. (1) first-frame pairing: Flutter-only. (2) Applies as-is: Disposer closes DB/HTTP; with RAII, simply dropping the half-built values closes sync resources, and the `Disposer` handles async ones. SQLite: two connections to the same file are allowed but avoid two writers; ensure the old `Connection`/pool is dropped before reopening. (3) Applies as-is: `Once`/`OnceLock` for `panic::set_hook` and `tracing::subscriber::set_global_default` (the latter errors if called twice: handle it).

### Uncaught errors
Set the app's error handlers first thing in `main` and send what they catch to the log and crash reporter:
- `FlutterError.onError`: errors the framework catches (build, layout, paint, gesture callbacks). The framework marks some as `FlutterErrorDetails.silent` (environment failures, e.g. an image that failed to load); release builds do not print them. Log a `silent` error as a warning (or breadcrumb), never as a crash: one broken avatar URL in a list otherwise fills the crash reporter.
- `PlatformDispatcher.instance.onError`: errors nothing caught (a failed `Future` nobody awaited); return `true` once reported. (`runZonedGuarded` around `runApp` does the same; `WidgetsFlutterBinding.ensureInitialized()` must then run inside that zone.)
- Controllers report their own errors through their observer (`Controller.observer`, `BlocObserver` in `bloc`): an awaited error inside `handle` reaches neither handler above. (See "Where the error goes" in `docs/rules/controllers.md`.)
Rust: `std::panic::set_hook` (log the panic + backtrace via `tracing::error!`; optionally forward to `sentry`), tokio task panics surface as `JoinError` (log when joining; use `JoinSet`/`TaskTracker`), plus the toolkit's error hook if any. "Silent" environment errors (image load failure) = log at `warn!`, not `error!`. Controller observer = a `tracing` event for every error in the controller task. `FlutterError.onError`/zones are Flutter-only.

### The error log and the reporter
A project with `ErrorUtil` starts its error log as the FIRST initialization step; a project with another reporter keeps it and follows the same order; a new project starts with this one. The log is first so every later step, and the failure of one, is recorded.
- **Where the code lives**: module in `packages/telemetry/`, DB in `packages/database/`; app glue (`isExpectedFailure`, the step, the gateway choice) in `lib/_core/telemetry/` of one app, `apps/<app>/lib/_core/telemetry/` of a monorepo. The module is plain Dart: imports no Flutter and nothing of the app.
- **The first step (`'Error log'`)** calls `startTelemetry(...)`: creates the folder, opens `logs.sqlite` in the application support directory (its own drift DB, never a table of the app's DB), reads the old lines into the buffer, builds the runtime (log buffer, queue, reporter, sender), connects `ErrorUtil` to it, registers its shutdown in the `Disposer` right after creation, starts the sender. If the DB cannot be opened (full disk, locked/corrupt file) it returns `null`: the app runs without the on-disk log and errors go to the console. Parameters: `isExpected: isExpectedFailure`, the app version, the gateway, whether a DSN is set, the project's own packages (for the fingerprint), and `enabled: false` until the user's setting is read.
- **`ErrorUtil` is a static facade**, not an injected service: `catch` blocks and zone handlers have no `Dependencies`. Before the first step connects it, errors go to the console and wait in memory (up to 100, each with its own time and log lines), so nothing before the log is lost.
- **Zone and handlers**: `main` runs everything in `appZone` (`runZonedGuarded` plus log capture so `print` reaches the log). `catchExceptions()` installs `FlutterError.onError` and `PlatformDispatcher.instance.onError` once (a retry must not wrap twice), `Controller.observer` set next to it. Code: `void main() => appZone(_start); Future<void> _start() async { try { final dependencies = await initializeApp(); runApp(DependenciesScope(dependencies: dependencies, child: const App())); } on Object { runApp(const App(home: StartupFailedScreen(onRetry: _start))); } }` and `runInitializationSteps(steps)` building `$MutableDependencies()`, per step `await step(dependencies)`; on error `await ErrorUtil.logError(error, stackTrace, hint: 'STARTUP ERROR', fatal: true); await ErrorUtil.settled(); await dependencies.disposer.dispose(); Error.throwWithStackTrace(StateError('Initialization failed at "$name": $error'), stackTrace);` finishing with `dependencies.freeze()`.
- **A failing step** is logged `STARTUP ERROR` (`fatal`), the steps before it disposed, the error goes on to the failed-startup screen; the log is closed last so the line is written.
- **Shutdown order** (what the log step registers): stop the sender, wait for records and queue counters already begun (`settled`), disconnect `ErrorUtil`, flush log lines to `logs.sqlite`, dispose the sender, close the DB. The gateway is closed when the user's switch goes off and on exit.
- **The sender** runs at start and every 5 minutes, only while the user's switch is on and the DSN is not empty (see "The Sentry DSN" in `docs/rules/configuration.md`).
- A test that starts the log uses an in-memory DB and a fake gateway; the console output of `l` is switched off in the test.
Rust: `tracing` + `tracing-subscriber` registry; a custom `Layer` (or `tracing-appender` 0.2.5, 2026-04-17, for rolling files) writes lines to the app log; a persistent `logs.sqlite` is optional (a rolling file is simpler and sufficient for a reader app; if kept, its own rusqlite connection, never in the app DB). `ErrorUtil` static facade = the `tracing` macros (global dispatcher: the one sanctioned global); "errors before the log connects are buffered up to 100" = `tracing_subscriber::reload` or install a buffering layer first. Crash reporting gateway: `sentry` 0.49.6 behind a user setting + DSN (opt-in; privacy default off). `enabled: false` until the setting is read = a `reload::Handle` filter toggled later. Sender every 5 minutes = `tokio::time::interval` task registered with the Disposer. Directory: `dirs` 7.0.0 / `directories` 6.0.0 `data_dir()`/`state_dir()`. Whether to include this whole pipeline for a hobby reader app is a scope decision (open question).

### Callbacks instead of references
A constructor can take functions as well as interfaces, so a class reaches the outside (asks for a value, reports an event) without holding a reference to what answers. Example: `ApiClientHttp(baseUrl: Config.apiUrl, middlewares: <ApiClientMiddleware>[ApiClient$AuthenticationMiddleware(getToken: session.accessToken, onUnauthorized: session.onUnauthorized, isPublic: (url) => publicPaths.contains(url.path)).call])`.
- The middleware does not know the authentication controller, storage or session; whoever creates it decides what callbacks do. The session tells the controller about a sign-out through its own callback. This breaks the cycle a client and an authentication controller otherwise make (each needs the other).
- Suits a plain-Dart package a Flutter app uses: the package declares `Future<String?> Function() getToken` and needs nothing from Flutter or the app.
- With several related callbacks, declare a small interface instead (`ITokenStorage` with `read` and `clear`) which the app implements.
Rust: Applies as-is: `Arc<dyn Fn() -> BoxFuture<'static, Option<String>> + Send + Sync>` closures, or a small trait (`TokenProvider`) as the rule suggests for several callbacks. Closures avoid `Arc` cycles (client <-> auth controller).

### Context shortcuts
- Widgets read the same things repeatedly (dependencies, localization, navigation): gather shortcuts behind one extension getter `context.ext`, returning an extension type over the context (`context.ext.dependencies`, `context.ext.push(page)`); helpers stay in one place, do not crowd `BuildContext` autocomplete, and the wrapper costs nothing at run time (`context_extension.dart`: `extension BuildContextX on BuildContext { AppContext get ext => AppContext(this); }`, `extension type AppContext(BuildContext _context) { Dependencies get dependencies => DependenciesScope.of(_context); void push(AppPage page); void pop(); }`).
- Group by area when it grows: `context.ext.lcl.errors`, `context.ext.settings.darkMode()` (read through an `InheritedModel` aspect).
- A shortcut reading something that can change takes `{bool listen = true}` and picks `dependOn...` or `get...` accordingly.
- Shortcuts that act (`context.ext.hapticLight()` checking the haptics setting first; `push`) read what they need with `listen: false`: they run in callbacks where subscribing is wrong.
- Shortcuts are for widgets only: nothing below the widgets takes a `BuildContext`.
Rust: Flutter-only (`BuildContext`, extension types). Analogue: a small `Ctx`/`UiContext` struct or trait in the UI crate bundling `Arc<Dependencies>`, navigator handle and localization; non-UI code never sees it. Toolkit dependent.

### HTTP clients
- A new project has its HTTP client in `packages/api_client/`: the `ApiClient` interface, `ApiClientBase` (holds middlewares, status mapping, decoding), and `ApiClientHttp` (sends through `package:http`). Fields/parameters take the `ApiClient` type. A project older than this layout has a concrete `ApiClient` and no `ApiClientHttp`: construct that and follow what the project has. When it lacks something, add in its pattern: a method next to `get`/`post` (in `ApiClient` and `ApiClientBase`) or a middleware. Do not add Dio or a second wrapper around `package:http`. Create once as an app-wide dependency with base URL and middlewares; close with the app (`close()` in `$disposeApp`, or a `d.disposer.defer` step); pass that instance to every data provider via constructor (one configuration, reused open connections).
- Init code: `d.apiClient = ApiClientHttp(baseUrl: Config.apiUrl, middlewares: <ApiClientMiddleware>[const ApiClient$LoggerMiddleware().call, const ApiClient$TimeoutMiddleware(Duration(seconds: 30)).call, ApiClient$AuthenticationMiddleware(/* ... */).call]);` then `ProductsDataProviderRemote(client: d.apiClient); OrdersDataProviderRemote(client: d.apiClient);`.
- Methods: `get(path, {query, headers})`, `post`, `put`, `patch(path, {headers, body})`, `delete(path, {query, headers, body})`; `body` is `Map<String, Object?>` sent as UTF-8 JSON. Each returns `APIClientResponse`: `body` = decoded JSON object (`{}` for an empty body; a top-level JSON array fails as `decoding_error`), plus `statusCode` and `headers`.
- Every failure leaves it as the sealed `APIClientException` (`statusCode`, `code`, `message`, `error`, `data`), never `ClientException`, `SocketException` or a bare status code. It is an `Exception`, not an `ExpectedException`: what passes unchanged is shown by `errorText` (see "Error messages" in `docs/rules/localization.md`) and reported.
- Mapping table (type / when (`code`) / what the data provider does):
  - `APIClientException$Network`: not sent, no connection, `statusCode` 0 (`network_error`); 5xx (`internal_server_error`); body could not be read (`body_stream_error`) -> passes it on.
  - `APIClientException$Authorization`: 401 and 403 (`unauthorized_error`); `data` = server's JSON error body if sent -> passes on; maps the code only where a 401 is an answer (wrong password on sign-in, sent without a token).
  - `APIClientException$Client`: other 4xx (`bad_request_error`); `data` = server's JSON error body such as `{"code": "email_taken", "message": "..."}` -> maps known codes to a feature type or `RejectedException`, rethrows the rest.
  - `APIClientException$Client`: 3xx (`redirection_error`), success body that is not JSON (`invalid_content_type_error`), body failed to decode (`decoding_error`, `data` holds the bytes), anything else (`unknown_error`) -> passes on.
- `TimeoutException` comes from a timeout middleware, not the client. A provider's test gives it a real `ApiClientHttp` over `MockClient` (see "Testing the data layer" in `docs/rules/testing.md`).
- A second client only for a real difference: different cache/cookie jar/middleware set (public CDN next to signed-in API); keep-alive on for API and off elsewhere; large downloads through the platform's own client (background download) so they do not hold up API calls.
- Head-of-line blocking is the reason to keep long transfers apart: on one connection a slow response holds up the requests behind it; HTTP/1.1 has it per connection, HTTP/2 multiplexes but still blocks at TCP level, HTTP/3 (QUIC) removes it; most backends serve HTTP/1.1. `dart:io` `HttpClient` opens a connection per concurrent request (`maxConnectionsPerHost` unlimited by default) and does not pipeline, so one client rarely blocks itself (checked locally: three concurrent requests used three connections; with `maxConnectionsPerHost = 1` they waited). Keep-alive only reuses a free connection; browsers open several per host. A client limited to few connections, or a proxy serialising them, does block.
Rust: `api_client` crate: `#[async_trait] pub trait ApiClient { async fn get(&self, path: &str, query: &[(&str,&str)], headers: ...) -> Result<ApiResponse, ApiError>; post/put/patch/delete }`, `ReqwestApiClient` holding ONE `reqwest::Client` (reqwest 0.13.5, updated 2026-09-08, 1.0B downloads; it already pools and reuses connections, supports HTTP/2, `timeout`, rustls/native-tls) created once, passed as `Arc<dyn ApiClient>` (matches "one instance, shared"). Reddit needs a descriptive `User-Agent`: set via `ClientBuilder::user_agent`. `ApiResponse { status: u16, headers, body: serde_json::Value }` (`{}`/`Value::Object(empty)` for empty body; top-level array -> `ApiError::Decoding`). Error enum (sealed family):
  `#[derive(thiserror::Error, Debug)] pub enum ApiError { Network{ code: &'static str, status: u16, source: Option<..> }, Authorization{ status: u16, data: Option<serde_json::Value> }, Client{ code: &'static str, status: u16, data: Option<serde_json::Value> } }` with `code`s `network_error`, `internal_server_error`, `body_stream_error`, `unauthorized_error`, `bad_request_error`, `redirection_error`, `invalid_content_type_error`, `decoding_error`, `unknown_error`; never leak `reqwest::Error` (convert at the client boundary). `reqwest::redirect::Policy` decides 3xx. Native HTTP client choice already justified: reqwest is the de-facto standard; second client only for a real difference (CDN images). Platform notes: on wasm reqwest uses the browser fetch (limited: no custom timeouts/connection control). Head-of-line blocking: reqwest/hyper multiplex HTTP/2 per host; set `pool_max_idle_per_host`/separate client only for large downloads.

### HTTP middleware
Cross-cutting work around every request (token, retries, timeouts, logging, connection state) is middleware of the one client, each kind in its own. Definitions:
- `ApiClientMiddleware` (in `package:api_client`) takes the inner handler and returns a handler wrapping it; `ApiClientHandler` = `Future<APIClientResponse> Function(APIClientRequest request, Map<String, Object?> context)`. `APIClientRequest` is the `package:http` request (headers can still change before sending); `context` is a map living for one call, shared by its middlewares.
- A middleware = a class with `ApiClientHandler call(ApiClientHandler innerHandler)` in `packages/api_client/lib/src/middleware/`, exported by `lib/api_client.dart`, like the existing `ApiClient$LoggerMiddleware` in `logger_mw.dart`; `ApiClientMiddlewareWrapper(onRequest:, onResponse:, onError:)` builds a small one from callbacks. The list takes their `.call` (the `implicit_call_tearoffs` lint asks for it, an extension type has no implicit one).
- The list wraps in order, the first outermost. With connection state, retry, authentication in that order, each retry passes authentication again and gets a fresh token, and "offline" is reported only after the last attempt. Middlewares run OUTSIDE the client's own error mapping: what one throws (a `TimeoutException`) reaches the caller as-is. (Checked with `MockClient`: order, refresh and retry, timeout.)
- `ApiClient$AuthenticationMiddleware({getToken: Future<String?> Function(), onUnauthorized: Future<String?> Function(String failedToken), isPublic: bool Function(Uri url)})`: public URL -> pass through; no token -> throw `APIClientException$Authorization(code: 'unauthorized_error', message: 'Not signed in.', statusCode: 0)` immediately; sets `Authorization: Bearer $token`; on `APIClientException$Authorization` with `statusCode == 401` asks `onUnauthorized(token)` for a fresh token (null -> rethrow), makes a COPY of the request (`_copy`: new `http.Request` with headers, `maxRedirects`, `bodyBytes`; a non-`http.Request` -> `StateError('Cannot resend a ...')`), sets the fresh token and calls `innerHandler` (NOT the client, which would pass the middleware again); a 403 rethrows (missing permission, no refresh).
- `ApiClient$TimeoutMiddleware(Duration timeout)`: `innerHandler(request, context).timeout(timeout)`; fails with `TimeoutException`; the request is not cancelled, it still runs and its answer is dropped.
- Behaviour bullets:
  - **Authentication**: adds the token from memory (see "Tokens" in `docs/rules/security.md`); on 401 refreshes once and retries once with a copy (stream-bodied request cannot be sent twice: fail); a 401 on a request sent without a token (sign-in, one-time code) is a wrong code, not an expired session: no refresh; a 403 is a missing permission: never sign out on it. It passes the token the failed request carried to `onUnauthorized` so a request that raced a refresh is retried with the new token. The retry goes to `innerHandler`, not the client. The refresh call goes through a client without this middleware (or to a path `isPublic` lets through) so a 401 for the refresh cannot start another refresh. Which requests are public (sign-in, sign-up, refresh) is an explicit list or a separate client, not "the token is null"; a protected request with no token fails at once with `APIClientException$Authorization`. Concurrent requests SHARE one refresh future; never serialize every request through the middleware to avoid duplicate refreshes.
  - **Retry**: only requests safe to repeat (`GET`, `HEAD`, `PUT`, `DELETE`, or a `POST` with an `Idempotency-Key` the server honours): a retried `POST` after a 500 or timeout can create the order twice. Only for `TimeoutException`, `APIClientException$Network` (no connection, 5xx) and `APIClientException$Client` with `statusCode` 408 or 429; never for another 4xx or a `decoding_error`. Send a copy each time. Wait longer each time (doubling with some randomness), stop after a few attempts, skip streaming responses (SSE). The client's exceptions carry no response headers: honouring `Retry-After` on 429/503 needs `ApiClientBase` to put it in the exception.
  - **Side effects**: a middleware may report to a controller (online after a response, offline on `APIClientException$Network(code: 'network_error')`) and rethrow; never swallows the error.
  - **Headers from memory**: values added to every request (selected store, warehouse) read once and kept in memory, not parsed from preferences each request.
  - **Logging** (`ApiClient$LoggerMiddleware`): method, path, status, time; never the `Authorization` header, cookies, or bodies with personal data.
Rust: Use `reqwest-middleware` 0.5.2 (2026-05-19; `ClientWithMiddleware`, `Middleware` trait with `handle(req, extensions, next)`, where `Extensions` = the per-call `context` map; list order = first outermost, same as the rule) with `reqwest-retry` 0.9.1 (2026-02-05; exponential backoff + jitter, retries transient errors; configure to GET/HEAD/PUT/DELETE and 408/429/5xx; it does not honour "POST without Idempotency-Key" by itself, so add a custom `RetryableStrategy`) and `reqwest-tracing` 0.7.1 (2026-05-19) for logging (ensure headers are not recorded). Alternative: `tower` 0.5.3 layers (`tower-http` 0.7.1) if the client is built on hyper directly. Custom auth middleware: implement `Middleware`, `req.try_clone()` for the retry copy (returns `None` for stream bodies = "fail instead"), share one refresh via `tokio::sync::Mutex` + generation counter or `futures::future::Shared`, send the retry via `next.clone().run(...)` (the inner handler). Timeout: `ClientBuilder::timeout(Duration::from_secs(30))` or `tokio::time::timeout`; unlike Dart, dropping/timeout CANCELS the in-flight request in Rust. Backoff alternatives: `backon` 1.7.0 (2026-12-02); `tokio-retry2` 0.9.1; avoid `backoff` 0.4.0 (2021, unmaintained). Honouring `Retry-After`: read the response header before mapping to `ApiError` (easy in Rust since the status/headers are available). Logger: never log `Authorization` (use `tracing` fields for method/path/status/elapsed only). Test with `wiremock` 0.6.5 (2025-08-24; within 12 months) as the `MockClient` analogue, or an in-process `tower` service.

### Feature level: config widgets
A feature's config widget (`example_config_widget.dart`) initializes and provides its controllers:
- In `initState` reads `DependenciesScope.of(context)`, builds the repository from shared services, creates controllers; disposes them in `dispose`.
- Exposes itself via an `InheritedWidget` (`ExampleConfigInhWidget({super.key, required this.state, required super.child})` with static `of(BuildContext)` using `getElementForInheritedWidgetOfExactType`, `assert(widget != null, 'ExampleConfigInhWidget was not found in element tree')`, `updateShouldNotify(old) => false; // prevent unnecessary rebuilds`).
- With authentication, the config widget listens to the authentication controller and initializes controllers when the state becomes authenticated: `void _authenticationListener() { if (_controllersCreated) return; if (_authenticationController.state case Authentication$AuthenticatedState()) { _controllersCreated = true; /* create the controllers that need a signed-in user */ } }`.
Rust: Equivalent: `FeatureScope` struct built from `&Dependencies`, owning controllers, `Drop` cancelling their tasks. How the scope is passed to child views is toolkit dependent. The "create controllers once on auth" guard (`_controllersCreated`) = build lazily on first `Authenticated` state (probably N/A for NoSleep: no auth).

### Reaching feature dependencies
Widgets below the config widget use `ExampleConfigInhWidget.of(context)`: e.g. `late final _exampleInhWidget = ExampleConfigInhWidget.of(context); late final _exampleDataController = _exampleInhWidget.exampleDataController;` and `ListenableBuilder(listenable: _exampleDataController, builder: ...)` in `build`.
Rust: Flutter-only mechanics. In Rust the child view receives the scope (or only the controller handle it needs) by reference/`Arc`; toolkit dependent.

### Interfaces and constructor injection
- Repositories and data providers ALWAYS have an interface and an implementation: `abstract interface class IExampleRepository` and `final class ExampleRepositoryImpl implements IExampleRepository` (`implements` an interface, not `extends` a base class). Tests replace them, and a second implementation (another backend, a cache) needs nothing above it to change; the interface costs a few lines.
- Models, controllers and widgets get NO interface by default: until there is a second implementation it is code that does nothing.
- Dependencies via constructors: `ExampleRepositoryImpl({required final ApiClient apiClient}) : _apiClient = apiClient;` and `ExampleController({required final IExampleRepository exampleRepository, /* ... */})`.
- Widgets get app-wide services from `DependenciesScope` and feature controllers from the feature scope; a widget never builds a repository and never holds one (see architecture.md).
- Never create a dependency inside a controller: it cannot be replaced in a test.
Rust: Applies as-is: traits + `Arc<dyn Trait>` only for repositories, data providers, the ApiClient, settings store, clock; concrete structs for models/controllers. Constructor injection `fn new(repo: Arc<dyn ExampleRepository>) -> Self`. Dyn async traits: `async-trait` 0.1.92 (2026-08-08) is the proven route; native `async fn` in traits works for generics but not `dyn` (use `trait-variant` 0.1.3 or boxed futures if avoiding the macro). Generics (`ExampleController<R: ExampleRepository>`) are an alternative with zero dyn cost but spread type parameters; prefer `Arc<dyn>` for parity with the rules.

## Examples (dependencies.md)
- `context_extension.dart`: `BuildContextX.ext`, `AppContext` extension type with `dependencies`, `push(AppPage)` (`AppNavigator.push`), `pop()`. Rust: Flutter-only; see Context shortcuts.
- `initialization.dart`: `typedef InitializationStep = FutureOr<void> Function(Dependencies dependencies);` `initializeApp({required Map<String, InitializationStep> steps, void Function(int percent, String step)? onProgress})` does `WidgetsFlutterBinding.ensureInitialized()..deferFirstFrame()`, `_catchErrors()`, sets `Controller.observer = const ReportingControllerObserver()`, `_runSteps`, and in `finally` `binding.addPostFrameCallback((_) => binding.allowFirstFrame())`; `_runSteps` reports progress `done * 100 ~/ steps.length` per step, on failure `_report(error, stackTrace, 'STARTUP ERROR')`, `await dependencies.disposer.dispose()`, `Error.throwWithStackTrace(StateError('Initialization failed at "$name": $error'), stackTrace)`, reports `(100, 'Done')`; `_catchErrors` guarded by `_errorsCaught` flag, wraps `FlutterError.onError` (silent errors not reported; chains `presentError` to keep the red screen), `PlatformDispatcher.instance.onError` returns `true`; `_report` hands to `Zone.current.handleUncaughtError` ("Never `print`, `debugPrint` or `developer.log`"); `ReportingControllerObserver implements IControllerObserver` (`onCreate`, `onDispose`, `onHandler`, `onStateChanged` no-ops; `onError` reports `'${controller.name} failed'`). Rust: `on_progress` callback drives a splash progress bar; `static ERRORS_CAUGHT: Once`.
- `dependencies.dart`: `Dependencies` (with `late final ExampleService exampleService; final Disposer disposer; Widget inject(...)`) and `DependenciesScope` (`maybeOf`, `of`, `_notFoundInheritedWidgetOfExactType` throwing `ArgumentError`, `updateShouldNotify => false` "Dependencies never change after startup"). Rust: immutable `Dependencies` struct.
- `settings_model.dart`: `enum SettingsAspect { locale, themeMode }`, `SettingsModel extends InheritedModel<SettingsAspect>` with `localeOf`, `themeModeOf` (via `InheritedModel.inheritFrom`), `updateShouldNotify` (any change) and `updateShouldNotifyDependent` (aspect-specific). Rust: two `watch` channels or toolkit signals; NoSleep needs theme (dark horror, maybe a light/system option) and locale.

---------------------------------------------------------------------------------------------------

## Crate verification table (crates.io API, queried 2026-12-11; "stale" = no release in the last 12 months, i.e. before 2025-12-11; none of these showed a yanked latest version)

| Crate | max stable | updated | total downloads | Verdict |
| --- | --- | --- | --- | --- |
| reqwest | 0.13.5 | 2026-09-08 | 1.03B | recommended HTTP client |
| serde | 1.0.230 | 2026-12-08 | 1.90B | recommended |
| serde_json | 1.0.157 | 2026-12-07 | 1.81B | recommended |
| serde_with | 3.25.0 | 2026-11-19 | 492M | optional (tolerant number parsing) |
| tokio | 1.54.1 | 2026-10-21 | 1.33B | recommended runtime |
| tokio-util | 0.7.20 | 2026-10-09 | 1.06B | recommended (CancellationToken, TaskTracker, codecs) |
| tokio-stream | 0.1.19 | 2026-07-22 | 653M | recommended |
| futures | 0.3.34 | 2026-11-02 | 1.03B | recommended |
| async-stream | 0.3.6 | 2024-10-01 | 425M | STALE (>12 mo) but official tokio-rs, complete; acceptable |
| thiserror | 2.0.21 | 2026-09-23 | 2.09B | recommended (library error enums) |
| anyhow | 1.0.105 | 2026-11-23 | 1.30B | recommended (app glue only) |
| tracing | 0.1.44 | 2025-12-18 | 1.18B | recommended (last release 11.8 months ago: borderline, still the standard) |
| tracing-subscriber | 0.3.23 | 2026-03-13 | 834M | recommended |
| tracing-appender | 0.2.5 | 2026-04-17 | 169M | optional (rolling log files) |
| sentry | 0.49.6 | 2026-11-16 | 74M | optional (crash reporting, opt-in) |
| rusqlite | 0.44.0 | 2026-12-10 | 186M | recommended SQLite binding (features bundled, hooks, blob, backup, ffi-sqlite-wasm-rs) |
| rusqlite_migration | 2.9.0 | 2026-11-23 | 5.6M | recommended migrations for rusqlite |
| tokio-rusqlite | 0.10.0 | 2026-11-20 | 3.1M | recommended async wrapper (small crate, active) |
| sqlx | 0.9.1 | 2026-11-18 | 215M | alternative (async, `migrate!`, compile-time queries) |
| refinery | 0.10.0 | 2026-10-02 | 14M | alternative migrations |
| diesel / diesel_migrations | 2.4.1 / 2.4.0 | 2026-12-04 / 2026-11-13 | 51M / 35M | alternative, heavier |
| sea-orm / sea-orm-migration | 2.0.4 / 2.0.4 | 2026-09-27 | 32M / 17M | alternative, heaviest |
| sqlite-wasm-rs | 0.7.0 | 2026-12-02 | 24M | only if web target keeps SQLite |
| reqwest-middleware | 0.5.2 | 2026-05-19 | 108M | recommended middleware |
| reqwest-retry | 0.9.1 | 2026-02-05 | 63M | recommended (needs custom strategy for POST) |
| reqwest-tracing | 0.7.1 | 2026-05-19 | 42M | optional logging |
| tower / tower-http | 0.5.3 / 0.7.1 | 2026-01-12 / 2026-08-31 | 950M / 721M | alternative middleware stack |
| backon | 1.7.0 | 2026-12-02 | 136M | recommended retry/backoff helper |
| tokio-retry2 | 0.9.1 | 2026-01-11 | 24M | alternative |
| backoff | 0.4.0 | 2021-12-14 | 123M | UNMAINTAINED, avoid |
| reqwest-eventsource | 0.6.0 | 2024-03-29 | 13.5M | STALE |
| eventsource-stream | 0.2.3 | 2022-02-17 | 41.9M | STALE |
| eventsource-client | 0.18.2 | 2026-11-16 | 10.3M | recommended SSE if needed |
| sse-stream | 0.3.0 | 2026-09-18 | 46M | alternative SSE |
| tokio-tungstenite | 0.30.0 | 2026-07-11 | 411M | WebSocket if needed |
| tokio-tungstenite-wasm / gloo-net | 0.10.0 / 0.8.0 | 2026-12-02 / 2026-11-15 | 1.6M / 30M | WebSocket on wasm |
| jsonrpsee | 0.26.2 | 2026-11-18 | 29M | JSON-RPC if needed |
| keyring | 4.2.0 | 2026-08-29 | 48M | OS keychain for tokens |
| dirs | 7.0.0 | 2026-09-05 | 457M | recommended config/data dirs |
| directories | 6.0.0 | 2025-01-12 | 90M | STALE (stable) |
| etcetera | 0.11.0 | 2025-10-28 | 161M | alternative |
| secrecy | 0.10.3 | 2024-10-09 | 230M | STALE (stable, feature-complete) |
| zeroize | 1.9.2 | 2026-11-17 | 1.0B | optional |
| scopeguard | 1.2.0 | 2023-07-17 | 1.27B | STALE (stable, ubiquitous) |
| async-trait | 0.1.92 | 2026-08-08 | 911M | recommended for `dyn` async traits |
| trait-variant | 0.1.3 | 2026-11-11 | 18.6M | alternative |
| mockall | 0.15.0 | 2026-06-28 | 206M | optional (prefer hand-written fakes) |
| wiremock | 0.6.5 | 2025-08-24 | 120M | recommended HTTP mocking (4 months old, ok) |
| insta | 1.49.0 | 2026-10-03 | 147M | optional (schema/snapshot tests) |
| rstest | 0.29.1 | 2026-11-29 | 166M | optional |
| toml | 1.2.3+spec-1.1.0 | 2026-11-25 | 1.28B | settings file |
| arc-swap | 1.9.5 | 2026-11-09 | 465M | optional (swappable shared config) |
| unicode-normalization | 0.1.26 | 2026-10-16 | 754M | optional (search normalization) |
| rust-i18n | 4.2.4 | 2026-09-29 | 6.2M | recommended i18n |
| fluent-bundle / fluent / i18n-embed | 0.16.0 / 0.17.0 / 0.16.0 | 2025-05-22 / 2025-05-23 / 2025-07-09 | 28M / 21M / 12M | alternative i18n, STALE (about 18-19 months) |
| cargo-semver-checks | 0.52.0 | 2026-12-02 | 0.8M | optional tooling |
| cargo-deny | 0.22.3 | 2026-12-03 | 8.7M | optional tooling |
| url / bytes / clap | 2.5.9 / 1.12.2 / 4.6.10 | 2026-11 | - | standard |
| figment | 0.10.19 | 2024-05-17 | 52.9M | STALE (not recommended; use `config` 0.15.27 / plain `toml`) |

Not verified on crates.io (named only as a pointer; check before use): `unicode-segmentation`, `futures::future::Shared` (part of `futures`, verified), `hyper`.

---------------------------------------------------------------------------------------------------

## Open questions / gaps

1. GUI toolkit undecided: everything marked "toolkit dependent" (config widget/scope exposure, `InheritedWidget`/`InheritedModel`/`context.ext` equivalents, `StateConsumer`/`ListenableBuilder` bindings, declarative navigator + desktop `setModule` shell, responsive phone/tablet/desktop switching (`screenSizeMaybeWhen`), dialogs/snackbars/`AdaptiveDialogWidget`, localization binding, first-frame/splash deferral, `AsyncDependency`, "build is pure"). Keep the UI-agnostic core (models, repositories, controllers, API client, database) free of any toolkit types so the choice can be made late.
2. Target platforms undecided: web (wasm) constrains SQLite (needs `sqlite-wasm-rs`/OPFS, or skip persistence), `reqwest` (browser fetch only), file/keychain APIs (`dirs`, `keyring` native only), `tokio` multi-thread (single-threaded on wasm), and `tokio-tungstenite` (use wasm variants). Decide whether web stays; if yes, split native/wasm via crate features (analogue of `portable.dart`).
3. No Rust equivalent of drift `watch()` (reactive queries): needs a hand-built change-notification broadcast owned by the DB object (rusqlite `hooks`), or reload-after-write; decide whether NoSleep needs reactive lists at all.
4. Drift schema dump + generated `stepByStep` helpers + migration tests from old snapshots: no Rust equivalent that generates them; `rusqlite_migration` / `sqlx::migrate!` give ordered migrations and `validate`, but old-schema snapshot tests must be hand-written.
5. The rule "failure is thrown, never returned" is reversed in Rust (`Result` is native). Decide the Rust form of the "controller is the single catch-all that reports to an observer" (suggest: a controller task wrapper that logs every `Err` via `tracing` and sets the error state), and how `ExpectedException` vs reported errors is expressed (`AppError::is_expected()`).
6. Stack traces: Dart errors carry stack traces via `throwWithStackTrace`; Rust errors need `std::backtrace::Backtrace`/`anyhow` captured at the boundary, or `tracing-error` (not verified) `SpanTrace`. Decide how much trace context the crash report needs.
7. `control` package semantics (`StateController`, `SequentialControllerHandler`, `DroppableControllerHandler`, `StateConsumer`, `Controller.observer`) are defined in `controllers.md` (another digest): the Rust controller design must come from that digest.
8. Localization: choose `rust-i18n` vs Fluent vs the toolkit's built-in; `.arb` files cannot be reused as-is (convert to the chosen format).
9. Scope decisions for a read-only reader app: whether to port the telemetry pipeline (`logs.sqlite`, queue, redaction, Sentry sender), analytics `MergedAnalyticsReporter`, authentication/user/session models, deletion feature, permissions model, WebSocket/SSE/RPC examples, cancellable multi-step import, `Disposer` (still useful for startup/shutdown of the DB and HTTP client). Likely trimmed to: HTTP client with retry, settings store, optional SQLite cache, localization, `tracing`.
10. Deprecation workflow (`#[deprecated]`, `cargo-semver-checks`) is only relevant if internal crates are published or shared; otherwise change code and callers in one commit.
11. Reddit-specific API concerns not covered by the rules (cursor pagination `after`, rate limits/`User-Agent`, `x-ratelimit-*` headers, `Retry-After` on 429, deeply nested comment tree JSON incl. `more` stubs) need design in the `api_client`/`article` features.
12. Native-memory/FFI disposal rule and `Mutex().synchronize` for shared disposers: moot with Rust RAII/tokio mutex.
13. Unverified claims to check before relying on them: `reqwest::Response::text()` decoding behaviour in 0.13.5; FTS5 enabled in the `bundled` SQLite build; sqlx-sqlite on wasm; clippy `arbitrary_source_item_ordering` availability.

## Proposed Rust project layout

Sketch only (no code). Principle: the rules' `lib/_core` + `lib/<feature>` + `packages/*` become a Cargo workspace whose crate graph enforces `widgets -> controller -> repository -> client/database`, and keeps everything except the final UI crate toolkit-free.

```
nosleep/
  Cargo.toml                    # [workspace], members = ["apps/*", "crates/*"], [workspace.dependencies] pinning versions above
  rust-toolchain.toml           # pinned toolchain
  Makefile / justfile           # fmt, clippy -D warnings, test --workspace (replaces scripts + make generate)
  docs/rules/                   # the ported rules
  apps/
    nosleep/                    # binary crate (= apps/<app>: main.rs, _core glue, per-platform shells)
      src/main.rs               # installs panic hook + tracing once, runs initialize(), then the UI
      src/initialization/       # named startup steps, Dependencies freeze, Retry (= lib/initialization/)
      src/_core/telemetry/      # app glue: is_expected(), reporter choice (= lib/_core/telemetry/)
  crates/
    api_client/                 # = packages/api_client: ApiClient trait, ReqwestApiClient, ApiError, middleware (auth, retry, timeout, logger), RejectedException equivalent
    database/                   # = packages/database: SQLite connection/pool, migrations (rusqlite_migration or sqlx), change-notify broadcast
    telemetry/                  # = packages/telemetry: tracing layers, redaction, optional sentry gateway (UI/toolkit free)
    nosleep_core/               # = lib/_core (non-widget): shared models (Subreddit, Post if shared), Clock trait, Settings store trait + Setting<T> entries, Disposer, errors common to features, localization keys
    feature_feed/               # = lib/feed: models/ (Post, SortMode, converters), data/ (FeedRepository trait + Impl, remote data provider, optional cache provider), controller/ (FeedController: state enum + watch channel, load/paginate; 4 sort modes)
    feature_search/             # subreddit search: models, data, controller
    feature_article/            # article_detail (by-id loader): models (Article, Comment tree), data (ArticleRepository), controller (ArticleController load(id) + retry)
    feature_bug_report/         # GitHub issue form: draft model, data (BugReportRepository over GitHub API with typed errors), controller (droppable submit)
    feature_settings/           # theme/locale/sort-default: settings repository + controller
    nosleep_ui/                 # = lib/_core/widget + widgets/ of every feature: the ONLY crate depending on the GUI toolkit; theme (dark horror tokens), shared widgets, per-feature widgets with desktop/tablet/mobile layouts, navigator, config scopes
```
Notes:
- Dependency direction (compile-time enforced): `nosleep_ui` -> feature controller modules (not repositories) ; feature crates -> `api_client`/`database`/`nosleep_core`; `api_client`, `database`, `telemetry` depend on nothing app-specific; the `nosleep` binary is the only place that wires concrete repositories into controllers (pure DI, `Arc<dyn Trait>`, one `Dependencies` struct, no statics).
- Each feature crate may be a module inside one `nosleep_features` crate instead if compile-time/maintenance overhead matters; keep the internal `models/ data/ controller/` layout and `pub use` only controller + models from `lib.rs` so the UI cannot reach a repository.
- `widgets/` subfolders (desktop/mobile) live only in `nosleep_ui` (toolkit dependent); `feature_*` crates contain no GUI code.
- Tests: per-crate unit tests with hand-written fakes for the traits; `wiremock` for `api_client`; in-memory SQLite for `database` and repository tests; migration test per release.
- Keep `nosleep_core` and all `feature_*` crates free of toolkit crates.
