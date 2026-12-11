# Разбор приложения NoSleep для Flutter-разработчика

Этот файл читается как экскурсия: мы берём **одно действие** (приложение стартует и показывает ленту, потом вы нажимаете «Hot») и идём по коду, который выполняется, от первой строки до пикселей. На каждой остановке есть слово «во Flutter это...», чтобы мост был под ногами. Общий обзор проекта лежит в [doc.md](../doc.md), мини-курс по языку в его Приложении A. Здесь только разбор.

Все фрагменты кода взяты из репозитория и сокращены. Если вы что-то поменяете в коде, сверяйтесь с самим файлом.

---

## 0. Карта: что есть что

| Во Flutter | В этом проекте | Где |
|---|---|---|
| `pubspec.yaml` одного пакета | **workspace** из 4 крейтов (пакетов) | `Cargo.toml` в корне |
| Dart-пакет без `flutter` внутри | крейт `nosleep-core` (логика без UI) | `crates/nosleep-core` |
| Виджеты | крейт `nosleep-ui` (Dioxus, пишем `rsx!`) | `crates/nosleep-ui` |
| `main.dart` + get_it | `apps/nosleep/src/main.rs` (собираем зависимости руками) | `apps/nosleep` |
| Мок-сервер для запросов | `apps/fake-server` | `apps/fake-server` |
| Bloc/Cubit с состояниями | `FeedController` + `FeedState` | `feed/controller.rs` |
| Repository | `FeedRepository` (трейт) и `FeedRepositoryImpl` | `feed/data.rs` |
| Dio/http-клиент | `HttpRedditApi` на `reqwest` | `reddit/http.rs` |
| `flutter_localizations` / arb | `Key` + `match` в `i18n.rs` | `i18n.rs` |
| `setState` / `ValueNotifier` | `Signal<T>` | `nosleep-ui` |
| `go_router` | `#[derive(Routable)] enum Route` | `app.rs` |
| `flutter test` | `cargo test` (тесты лежат **в тех же файлах**, внизу) | везде |
| `--dart-define` | `option_env!("NOSLEEP_...")` (читается при сборке) | `main.rs` |

Главное правило слоёв (его проверяет компилятор, а не соглашение): `nosleep-core` **ничего не знает** про UI. UI знает только про контроллеры и модели.

---

## 1. Остановка первая: старт, `main.rs`

```rust
fn main() {
    nosleep_ui::run(build_dependencies);
}
```

Вся программа начинается с функции `main`. Она делает одно: передаёт в UI **функцию**, которая умеет собрать зависимости (во Flutter вы бы сделали `runApp(MyApp(deps: ...))`).

Сама сборка выглядит так:

```rust
fn build_dependencies() -> Dependencies {
    let api: Rc<dyn RedditApi> = if option_env!("NOSLEEP_DEMO").is_some() {
        Rc::new(DemoRedditApi)                 // демо: данные зашиты в код
    } else {
        Rc::new(HttpRedditApi::new(...)...)    // настоящий HTTP
    };
    Dependencies::new(api, Rc::new(SystemClock), AppConfig { ... })
}
```

Что здесь нового для вас:

- **`option_env!`** читает переменную окружения **во время компиляции**. Это аналог `--dart-define`. Значит, чтобы переключить сервер, нужно пересобрать приложение (`NOSLEEP_API_BASE=... just ...`).
- **`Rc<dyn RedditApi>`** читается как «общий счётчик ссылок на что-то, что умеет `RedditApi`». `dyn` это «интерфейс, конкретный тип неизвестен». Во Flutter это просто тип `RedditApi` (абстрактный класс), а в Rust тип-интерфейс нужно явно пометить `dyn`.
- **`Rc`** (reference counter) позволяет нескольким владельцам держать один объект. Объект умирает, когда исчезает последняя ссылка. Это замена «просто передать ссылку» из Dart, где сборщик мусора решает всё за вас.
- Реальный клиент и демо-клиент подменяются **в одном месте**. Остальной код видит только `RedditApi`. Это тот же принцип, что `get_it.registerSingleton<Api>(Fake())` в тестах.

Так как `HttpRedditApi::new` возвращает `Result` (создание клиента может не удаться), здесь стоит `panic!` с понятным сообщением. Это «корень композиции»: если приложение не может даже начать работу, падать сразу и громко честнее всего. Ниже по коду паник нет.

---

## 2. Остановка вторая: `Dependencies`, чистый DI

Файл `crates/nosleep-core/src/dependencies.rs`:

```rust
pub struct Dependencies {
    pub feed: Rc<FeedController>,
    pub article: Rc<ArticleController>,
    pub clock: Rc<dyn Clock>,
    pub config: AppConfig,
}

impl Dependencies {
    pub fn new(api: Rc<dyn RedditApi>, clock: Rc<dyn Clock>, config: AppConfig) -> Self {
        let feed_repo = Rc::new(FeedRepositoryImpl::new(api.clone(), PAGE_SIZE));
        let article_repo = Rc::new(ArticleRepositoryImpl::new(api));
        Self {
            feed: Rc::new(FeedController::new(feed_repo)),
            article: Rc::new(ArticleController::new(article_repo)),
            clock, config,
        }
    }
}
```

- Это **обычный конструктор**, никакого `get_it` и никаких статических синглтонов. `api.clone()` на `Rc` не копирует объект, а только увеличивает счётчик. Это дёшево.
- `struct` это класс без наследования, только поля. Методы лежат в отдельном блоке `impl`.
- `Self { ... }` создаёт экземпляр. Поля `clock, config` без двоеточия это короткая запись `clock: clock` (как в Dart `this.clock`).
- UI получает готовый `Dependencies` и **не может** добраться до репозитория или HTTP. Поле `feed` типа `FeedController` отдаёт ему только то, что контроллер выставил наружу.

`Clock` это тоже зависимость: время можно подменить в тестах (иначе «3 часа назад» нельзя проверить).

---

## 3. Остановка третья: `StateCell`, самодельный `ValueNotifier`

`crates/nosleep-core/src/state.rs`:

```rust
pub struct StateCell<S: Clone> {
    state: RefCell<S>,
    listeners: RefCell<Vec<Listener<S>>>,
}

pub fn set(&self, next: S) {
    *self.state.borrow_mut() = next.clone();
    let listeners: Vec<Listener<S>> = self.listeners.borrow().clone();
    for l in listeners { l(&next); }
}
pub fn subscribe(&self, listener: impl Fn(&S) + 'static) { ... }
```

Это почти дословно `ValueNotifier<S>` из Flutter: храним значение, при `set` зовём всех слушателей.

Новое для вас здесь:

- **`RefCell`** даёт изменять значение, даже когда на объект есть только общая ссылка (`&self`). В Rust по умолчанию общие ссылки только для чтения. `RefCell` переносит проверку «одновременно читают и пишут?» из компиляции в рантайм. Если вы нарушите это, будет паника, а не молчаливая гонка.
- **`impl Fn(&S) + 'static`** это «любая функция, принимающая `&S`». `'static` значит, что функция не держит временные ссылки на что-то, что умрёт раньше.
- **Копия списка слушателей перед вызовом** это защита: слушатель мог бы во время вызова сам подписаться или поставить состояние. Без копии получился бы конфликт займов.

`StateCell` не `Send` и не `Sync` (однопоточный). Это сознательно: UI живёт в одном потоке (в браузере иначе нельзя).

---

## 4. Остановка четвёртая: четыре состояния контроллера

`crates/nosleep-core/src/feed/controller.rs`. Это сердце логики, поэтому идём медленно.

```rust
pub enum FeedState {
    Idle(FeedData),
    Processing(FeedData),
    Successful(FeedData),
    Error { data: FeedData, error: AppError },
}
```

Во Flutter вы бы написали `sealed class FeedState` с четырьмя подклассами. В Rust это **один `enum`, у каждого варианта есть данные**. Правило из FAgent: **каждое состояние несёт данные** (`FeedData`: посты, курсор, флаги). Поэтому экран никогда не «пустеет», пока идёт загрузка следующей страницы: список остаётся в состоянии `Processing`.

`FeedData` содержит **курсор** (`after`). Он лежит в состоянии, а не в поле контроллера. Если страница не загрузилась, курсор не сдвинулся и в списке нет дыры.

### `load`: загрузка первой страницы

```rust
pub async fn load(&self, subreddit: &str, sort: SortMode) {
    let _turn = self.queue.lock().await;            // 1
    let mut data = FeedData { subreddit: ..., sort, ..FeedData::default() };
    self.cell.set(FeedState::Processing(data.clone()));   // 2
    match self.repo.page(subreddit, sort, None).await {   // 3
        Ok(page) => { ...; self.cell.set(FeedState::Successful(data.clone())); }
        Err(e)   => { observe(&error); ...; self.cell.set(FeedState::Error { ... }); }
    }
    self.cell.set(FeedState::Idle(data));            // 4
}
```

1. **Очередь.** `queue` это асинхронный мьютекс. Пока один `load` или `paginate` не закончился, следующий ждёт. Так два запроса не перемешаются и не затрут друг друга. Во Flutter для этого часто пишут флаг `_isLoading`, здесь это более надёжно.
2. Сначала публикуем `Processing`, экран показывает спиннер.
3. **`match`** разбирает `Result` на `Ok` и `Err`. Компилятор не даст забыть ни тот ни другой случай. Это замена `try/catch`.
4. В конце всегда `Idle`: рецепт «процесс → успех/ошибка → покой».

Слово **`.await`** значит «подожди результат, но не блокируй поток». Пока мы ждём сеть, UI жив. Подробнее про это ваши прошлые вопросы про tokio: сам Rust даёт `async/await` и `Future`, а «будильник», который их будит, приносит платформа (в браузере) или tokio (на десктопе и мобильных).

### `paginate`: двойная защита

```rust
let first = self.data();
if !first.has_more || first.after.is_none() { return; }     // защита 1
let wanted_cursor = first.after.clone();
let _turn = self.queue.lock().await;
let mut data = self.data();
if !data.has_more || data.after != wanted_cursor { return; } // защита 2
```

`paginate` вызывается на каждое событие прокрутки у низа списка. Первая защита отсекает бесполезные вызовы, не занимая очередь. Вторая нужна, потому что пока вы ждали в очереди, **предыдущий вызов мог уже загрузить ту же страницу** (или `load` сбросил список). Сравнение курсора это «я всё ещё нужен?».

### Ошибки и `Result`

`Result<T, E>` это `Ok(значение)` или `Err(ошибка)`. Оператор **`?`** означает «если `Err`, верни его из этой функции сразу». Исключений в Rust нет. Это видно в типах функции: `-> Result<FeedPage, ApiError>` честно говорит «я могу не получиться».

`ApiError` и `AppError` описаны в `error.rs` через `thiserror`. `AppError::is_expected()` решает в **одном месте**, что считать ожидаемым (нет сети, 404, 429), а что похоже на баг. Ожидаемое только логируется, неожиданное ушло бы в краш-репорт.

---

## 5. Остановка пятая: репозиторий и `async_trait`

`feed/data.rs`:

```rust
#[async_trait(?Send)]
pub trait FeedRepository {
    async fn page(&self, subreddit: &str, sort: SortMode, after: Option<&str>)
        -> Result<FeedPage, ApiError>;
}
```

- **`trait`** это интерфейс (`abstract class` во Flutter). Реализует его `FeedRepositoryImpl` (в продакшене) и фейк в тестах.
- **`#[async_trait(?Send)]`** это макрос. В Rust трейты пока неудобно делают `async fn`, и макрос это сглаживает. `?Send` значит «футуры не нужно уметь отправлять в другой поток», потому что наш UI однопоточный.
- **`Option<&str>`** это «может быть `null`». Во Flutter `String?`. Rust заставляет проверить: нельзя вызвать метод у `None`.
- Репозиторий здесь тонкий: он просто зовёт `api.fetch_feed(...)` и подставляет размер страницы. Вся «умная» работа в контроллере.

Ниже по цепочке `RedditApi` (`reddit/mod.rs`) это ещё один интерфейс, уже про сеть. У него три реализации: `HttpRedditApi` (настоящая сеть), `DemoRedditApi` (зашитые данные), а в тестах фейки.

---

## 6. Остановка шестая: HTTP и парсинг

`reddit/http.rs`: `HttpRedditApi::get_text` делает запрос через `reqwest` и превращает статус в **типизированную ошибку**:

```rust
match resp.status().as_u16() {
    200..=299 => resp.text().await.map_err(...),
    429 => Err(ApiError::RateLimited),
    403 | 404 | 410 => Err(ApiError::NotFound),
    other => Err(ApiError::Status(other)),
}
```

Диапазоны `200..=299` и список через `|` прямо в `match`. Экран потом покажет текст по типу ошибки, а не «Exception: ...».

`reddit/parse.rs` разбирает JSON **вручную** через `serde_json::Value`, а не кодогенерацией. Причина в том, что JSON из сети недоверенный. Мы:

- пропускаем посты и комментарии без `id`;
- проверяем `permalink`: это должен быть путь вида `/r/...`, иначе (например `@evil.tld/x`) мы подставляем безопасный `/comments/{id}`, чтобы ссылка «Open on Reddit» не вела на чужой сайт;
- разворачиваем дерево комментариев **стеком, а не рекурсией**: очень глубокая ветка иначе переполнила бы стек, а в Rust это завершает процесс. Для этого есть тест на 5000 уровней.

Во Flutter вы обычно доверяете `fromJson`. Здесь привычка «сеть может прислать что угодно» зашита в код.

---

## 7. Остановка седьмая: UI, `app.rs`

Теперь мы в `nosleep-ui`. Пишем на **Dioxus**: компоненты это функции, возвращающие `Element`, разметка пишется макросом `rsx!`.

```rust
#[component]
pub fn App() -> Element {
    let deps = use_hook(crate::build_dependencies);
    use_context_provider(|| deps.clone());
    ...
    let feed_sig = use_signal(|| deps.feed.state());
    use_hook({
        move || {
            deps.feed.subscribe(move |s| {
                let mut f = f;
                f.set(s.clone());
            });
            spawn(async move { feed.load(DEFAULT_SUBREDDIT, SortMode::default()).await });
        }
    });
    rsx! { style { dangerous_inner_html: CSS }  Router::<Route> {} }
}
```

Соответствия:

| Dioxus | Flutter |
|---|---|
| `#[component] fn App() -> Element` | `class App extends StatelessWidget` |
| `rsx! { div { class: "x", "текст" } }` | `Container(child: Text('текст'))` |
| `use_signal(|| ...)` | `ValueNotifier` + `ValueListenableBuilder` в одном флаконе |
| `use_context_provider` / `use_context` | `Provider` / `context.read` |
| `use_hook(...)` | код в `initState` (выполняется один раз) |
| `spawn(async move { ... })` | запуск `Future` без `await` («fire and forget») |

Ключевая идея: **мост контроллер → UI** это ровно один `subscribe` в корне. Контроллер публикует состояния, слушатель копирует их в `Signal`, а все компоненты читают сигнал. При изменении сигнала Dioxus перерисовывает только тех, кто его прочитал. Подписка делается один раз, так что утечек слушателей нет.

Две странности, на которых все спотыкаются:

1. **`let mut f = f;`** внутри слушателя. `Signal` это `Copy` (дешёвая «ручка»), но чтобы вызвать `set`, нужна `mut`-переменная. Слушатель `Fn`, он не может менять захваченное, поэтому мы делаем копию внутри.
2. **`move` в замыканиях.** `move || ...` забирает захваченные переменные во владение замыкания. Без него Rust не пустит замыкание «жить дольше», чем функция, где оно создано. Если вам нужно использовать переменную и после, сделайте `.clone()` до замыкания (вы видели `let deps = deps.clone();` везде в `feed_pane.rs`).

### Роутер

```rust
#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[layout(Shell)]
        #[route("/")]            Home {},
        #[route("/story/:id")]   Story { id: String },
        #[route("/report")]      Report {},
}
```

Маршруты это `enum`. Параметр `:id` становится полем `id: String`. Опечатка в имени маршрута это ошибка компиляции, а не «страница не найдена» в рантайме.

`Shell` это **layout**: общая оболочка. Она всегда показывает ленту (`FeedPane`) и «окно деталей» (`Outlet`). Что видно на телефоне, планшете, десктопе, решает CSS по ширине экрана, а не код (см. `assets/main.css`: пороги 600 и 1024 px).

---

## 8. Остановка восьмая: нажали «Hot», `feed_pane.rs`

```rust
let reload = {
    let deps = deps.clone();
    move |sort: SortMode| {
        let deps = deps.clone();
        let (subreddit, mut sort_sig) = (ui.subreddit, ui.sort);
        sort_sig.set(sort);
        spawn(async move { deps.feed.load(&subreddit(), sort).await });
    }
};
```

и в разметке:

```rust
button {
    class: if s == current_sort { "chip active" } else { "chip" },
    onclick: { let reload = reload.clone(); move |_| reload(s) },
    "{lang.sort_name(s)}"
}
```

Что происходит по шагам:

1. Нажатие вызывает `reload(Hot)`.
2. Сигнал `ui.sort` меняется, кнопка получает класс `active`.
3. `spawn(async ...)` запускает `deps.feed.load(...)` **не блокируя UI**.
4. `load` ставит `Processing`: слушатель кладёт состояние в `Signal`, `FeedPane` перерисовывается и показывает спиннер (список пока пуст, потому что `load` сбрасывает данные).
5. Запрос уходит в сеть. Пока он идёт, интерфейс отзывчив (это `.await`).
6. Ответ парсится, приходит `Successful`, затем `Idle`. Сигнал меняется, на экране новые карточки.

Это тот же путь, который вы видели в логах fake-server: `GET /r/nosleep/hot.json?limit=10&raw_json=1`.

### Поиск с задержкой (debounce)

```rust
let ticket = guard.next();
spawn(async move {
    sleep_ms(DEBOUNCE_MS).await;
    if !guard.is_current(ticket) { return; }   // пользователь успел напечатать ещё
    ...
});
```

`StaleGuard` выдаёт номерок. Если пока мы спали, выдали новый, значит наш номерок устарел, и мы молча выходим. Во Flutter это `Timer` с `cancel()` или `rxdart.debounceTime`. Тут нет ни таймера, ни потока: просто «проснулся, проверил, актуально ли».

`timer.rs` показывает ещё одну вещь Rust: **условную компиляцию**. В браузере нет tokio, поэтому там `gloo_timers`, а на остальных платформах `tokio::time::sleep`. Атрибут `#[cfg(target_arch = "wasm32")]` решает, какая из двух функций вообще попадёт в сборку.

### Бесконечная прокрутка

`onscroll` считает, сколько осталось до низа, и при `< 400` вызывает `paginate()`. Он вызывается много раз подряд, и именно поэтому в контроллере две защиты.

---

## 9. Остановка девятая: открыли статью, `article_view.rs`

Тап по карточке это `Link { to: Route::Story { id: post.id.clone() } }`. Роутер меняет страницу, и `StoryView` в `use_effect(use_reactive!(|id| ...))` запускает `deps.article.load(&id)`. `use_reactive!` нужен, чтобы эффект перезапускался при смене `id` (без него он «застыл» бы на первом значении, как переменная в `initState`). Состояние показывается так же, как у ленты: спиннер, ошибка с повтором, статья.

Тело поста и комментарии приходят как **Markdown**. Показывать его как есть опасно, поэтому `markdown.rs::to_safe_html`:

- сырой HTML внутри текста превращается в обычный текст (его экранирует писатель HTML);
- ссылки разрешены только `http`, `https`, `mailto`, остальные становятся `#`;
- картинки не грузятся, остаётся только `alt`;
- у каждой ссылки `target="_blank" rel="noopener noreferrer"`, чтобы она не заменяла страницу приложения.

Это не Flutter-виджет `Text`, который ничего не интерпретирует. В Dioxus мы вставляем HTML в страницу, поэтому санитайзинг обязателен.

---

## 10. Остановка десятая: тексты и языки, `i18n.rs`

```rust
pub enum Key { AppTitle, SearchHint, Loading, ... }

fn en(k: Key) -> &'static str { match k { Key::AppTitle => "NoSleep", ... } }
fn ru(k: Key) -> &'static str { match k { Key::AppTitle => "NoSleep", ... } }
```

**Добавьте новый `Key`, не добавив перевод, и проект не соберётся.** Во Flutter с `.arb` пропущенный перевод вы заметили бы на экране. Здесь это ошибка компиляции, потому что `match` обязан покрыть все варианты. Это самое наглядное преимущество `enum` + `match`.

Множественные числа делает `plural_ru`: по-русски три формы (1 комментарий, 2 комментария, 5 комментариев, но 11 комментариев и 21 комментарий). Это обычная функция с тестами.

---

## 11. Остановка одиннадцатая: тесты

Тесты лежат **в том же файле**, в конце, в блоке:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_queued_paginates_fetch_one_page() { ... }
}
```

`#[cfg(test)]` значит «этот код есть только при `cargo test`», в релиз он не попадает. Так делают в Rust по умолчанию. Тесты видят приватные функции модуля, поэтому не нужно ничего выставлять наружу ради проверки.

Что стоит посмотреть:

- `feed/controller.rs` (тесты внизу): написан **фейковый репозиторий вручную**. Он отвечает по сценарию и записывает, какие курсоры у него спрашивали. Тест проверяет не только результат, но и **последовательность состояний** (`Processing` → `Successful` → `Idle`).
- `reddit/parse.rs`: тесты на JSON-файлах из `tests/fixtures`, на 5000-уровневую вложенность и на «враждебные» `permalink`.
- `apps/fake-server`: 5 тестов поднимают настоящий сервер и гоняют **настоящий** `HttpRedditApi`, проверяя 429, 500, 404.

Запуск: `cargo test --workspace`. Один тест: `cargo test two_queued`.

---

## 12. Что вы встретите постоянно (шпаргалка по ошибкам и приёмам)

| Вы видите | Что это значит | Что делать |
|---|---|---|
| `borrow of moved value` | значение уже передали, больше им владеть нельзя | `.clone()` до передачи или передавать `&ссылку` |
| `cannot borrow ... as mutable` | пытаетесь менять через общую ссылку | `let mut`, или `RefCell`, или `Signal` |
| `future cannot be sent between threads` | футура держит что-то не-`Send` (например `Rc`) | у нас она `?Send`, значит запускайте её через `spawn` Dioxus, не `tokio::spawn` |
| `match` ругается на «non-exhaustive» | вы не обработали вариант `enum` | добавьте ветку. Именно ради этого всё и сделано |
| `.unwrap()` | «если ошибка, упади». В проекте запрещён вне тестов | `match`, `?`, или осмысленный дефолт с комментарием |
| `&str` и `String` | `&str` это «взгляд» на текст, `String` это владеющая строка | параметры принимают `&str`, поля хранят `String` |
| `impl Trait for Type` | реализация интерфейса для типа | то же, что `implements` |
| `#[derive(Debug, Clone, PartialEq)]` | компилятор пишет `toString`, `copyWith`-подобный клон и `==` за вас | просто добавляйте нужные |

Три отличия от Dart, которые ломают привычки сильнее всего:

1. **Нет `null` и нет исключений.** Есть `Option<T>` и `Result<T, E>`, и компилятор заставляет их разобрать.
2. **Всё неизменяемо, пока не написали `mut`.** `let x = 5; x = 6;` не скомпилируется.
3. **У значения один владелец.** Присваивание `let b = a;` для `String` **перемещает** значение, `a` больше нельзя использовать. Для чисел и `Copy`-типов (как `Signal`) это обычное копирование.

---

## 13. Практика: упражнения по возрастанию сложности

Делайте по одному, после каждого запускайте `cargo test --workspace`.

1. **Поменять размер страницы.** `PAGE_SIZE` в `dependencies.rs` с 10 на 5. Запустите `just web-demo` и убедитесь, что страницы по 5 штук. *(Учит: константы, где живёт конфигурация.)*
2. **Добавить строку интерфейса.** Добавьте `Key::Settings` в `i18n.rs` и **не** добавляйте перевод. Прочитайте ошибку компилятора, потом добавьте en и ru. *(Учит: `enum` + `match`, ошибки компилятора как помощь.)*
3. **Новый факт в карточке.** Покажите на карточке имя сабреддита (`post.subreddit`, поле уже есть в модели) рядом с автором. Образец: как в `feed_pane.rs` выводятся автор и бейджи (`if post.over_18 { span { class: "badge", ... } }`). *(Учит: `rsx!`, `if` внутри разметки.)*
4. **Новый тест.** В `time_ago.rs` добавьте проверку «1 минута» (`now - 60`) и «59 секунд». *(Учит: `#[test]`, `assert_eq!`.)*
5. **Новая сортировка.** Добавьте вариант в `SortMode` (`models.rs`). Компилятор сам покажет все места, где нужно дописать ветку (`as_path`, `sort_name`, `ALL`, fake-server). *(Учит: как `enum` ведёт вас по коду.)*
6. **Посмотреть запросы вживую.** `just fake-server` в одном терминале, `just web-fake` в другом. Нажимайте на сортировки и смотрите лог сервера. *(Связывает UI, контроллер и HTTP.)*
7. **Сломать на спор.** Уберите из второй защиты в `paginate` сравнение `data.after != wanted_cursor` и запустите `cargo test two_queued`: тест упадёт (я это проверил). Верните обратно (`git checkout crates/nosleep-core/src/feed/controller.rs`). *(Показывает, зачем тесты на гонки.)*

---

## 14. Где что лежит, на одной странице

```
crates/nosleep-core/src
  lib.rs              список модулей
  models.rs           Post, Comment, Article, SortMode
  error.rs            ApiError, AppError, is_expected
  state.rs            StateCell (наш ValueNotifier), observe
  dependencies.rs     сборка контроллеров (DI)
  feed/ article/      repository + controller + 4 состояния
  reddit/             trait RedditApi, http.rs, parse.rs, demo.rs
  search.rs           debounce-номерки, выбор сабреддита
  bug_report.rs       форма «сообщить об ошибке», ссылка на GitHub issue
  markdown.rs         безопасный Markdown
  i18n.rs             тексты en/ru, plural_ru
  time_ago.rs         «5 мин назад» и Clock

crates/nosleep-ui/src
  app.rs              корень, Route, Shell (layout)
  feed_pane.rs        лента, поиск, сортировка, пагинация
  article_view.rs     статья и комментарии
  report_view.rs      форма сообщения об ошибке
  timer.rs            sleep для web и native
  android_back.rs     системная «Назад» на Android
assets/main.css       вся тема и адаптивность

apps/nosleep/src/main.rs    точка входа
apps/fake-server/src/main.rs  локальный «Reddit»
```

Куда смотреть, если...

- **...не грузится лента:** `reddit/http.rs` (запрос), потом `parse.rs` (разбор), потом `feed/controller.rs` (состояния).
- **...неправильный текст на экране:** `i18n.rs`.
- **...поехала вёрстка:** `assets/main.css`, пороги 600 и 1024 px.
- **...странная пагинация:** тесты внизу `feed/controller.rs`.

---

## 15. Честно о том, чего здесь нет

- Настоящий Reddit из этой среды не проверялся (нет доступа, а в браузере CORS требует прокси).
- Измерений скорости нет. Утверждение «на Rust быстрее» для этого приложения не подтверждено цифрами, и для ленты с сетью оно почти не важно.
- Android проверен на эмуляторе, iOS на симуляторе, реальные устройства не пробовали.
- Список комментариев и ленты не виртуализирован: на очень длинных списках это будет заметно.
- Приложение сделано в WebView-подходе Dioxus. Ощущение прокрутки и анимаций может отличаться от Flutter и нативных SwiftUI/Compose.
