//! Localization (en, ru). Typed keys + exhaustive `match`: a missing translation is a
//! compile error, not a blank label at runtime. Plurals are real functions (Russian
//! needs three forms). For this app's size that beats a runtime catalogue; the Fluent
//! route stays open if the string count grows (see docs).

use crate::bug_report::{BugLabel, BugReportError};
use crate::error::{ApiError, AppError, NetworkFailure};
use crate::models::SortMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    En,
    Ru,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Ru];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
        }
    }
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ru => "Русский",
        }
    }
    /// From a browser/OS locale tag like `ru-RU`; anything unknown is English.
    pub fn from_tag(tag: &str) -> Lang {
        if tag.trim().to_ascii_lowercase().starts_with("ru") {
            Lang::Ru
        } else {
            Lang::En
        }
    }
}

/// Unit for [`Lang::time_ago_text`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeUnit {
    Min,
    Hour,
    Day,
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    AppTitle,
    JustNow,
    SearchHint,
    Loading,
    NoStories,
    NoStoriesHint,
    TryAgain,
    LoadMore,
    Back,
    NoComments,
    OpenOnReddit,
    SelectStory,
    Nsfw,
    Spoiler,
    Pinned,
    Locked,
    ReportBug,
    BugTitleLabel,
    BugDescriptionLabel,
    BugTypeLabel,
    BugOpen,
    BugHint,
    Language,
    ErrorTitle,
    ErrNetwork,
    ErrTimeout,
    ErrConnect,
    ErrNotFound,
    ErrRateLimited,
    ErrServer,
    ErrUnexpected,
    ErrTitleEmpty,
    ErrTitleTooShort,
    ErrTitleTooLong,
    ErrDescriptionEmpty,
    ErrBugRepoInvalid,
}

impl Lang {
    pub fn t(self, key: Key) -> &'static str {
        match self {
            Lang::En => en(key),
            Lang::Ru => ru(key),
        }
    }
}

fn en(k: Key) -> &'static str {
    match k {
        Key::AppTitle => "NoSleep",
        Key::JustNow => "just now",
        Key::SearchHint => "Search a subreddit (3+ letters)",
        Key::Loading => "Loading…",
        Key::NoStories => "No Stories Found",
        Key::NoStoriesHint => "Try another subreddit.",
        Key::TryAgain => "Try again",
        Key::LoadMore => "Load more",
        Key::Back => "Back",
        Key::NoComments => "No comments yet",
        Key::OpenOnReddit => "Open on Reddit",
        Key::SelectStory => "Select a story to read",
        Key::Nsfw => "NSFW",
        Key::Spoiler => "Spoiler",
        Key::Pinned => "Pinned",
        Key::Locked => "Locked",
        Key::ReportBug => "Report a bug",
        Key::BugTitleLabel => "Title",
        Key::BugDescriptionLabel => "What happened?",
        Key::BugTypeLabel => "Type",
        Key::BugOpen => "Continue on GitHub",
        Key::BugHint => "Opens a pre-filled GitHub issue. You send it from your own account.",
        Key::Language => "Language",
        Key::ErrorTitle => "Something went wrong",
        Key::ErrNetwork => "Network error. Check your connection and try again.",
        Key::ErrTimeout => "The server took too long to answer. Try again.",
        Key::ErrConnect => "Cannot reach the server. Check that you are online.",
        Key::ErrNotFound => "Nothing here: the subreddit or post does not exist or is private.",
        Key::ErrRateLimited => "Reddit asked us to slow down. Try again in a minute.",
        Key::ErrServer => "Reddit is having trouble. Try again later.",
        Key::ErrUnexpected => "Unexpected error.",
        Key::ErrTitleEmpty => "Enter a title.",
        Key::ErrTitleTooShort => "Title is too short.",
        Key::ErrTitleTooLong => "Title is too long.",
        Key::ErrDescriptionEmpty => "Describe the problem.",
        Key::ErrBugRepoInvalid => "Bug reports are not set up in this build.",
    }
}

fn ru(k: Key) -> &'static str {
    match k {
        Key::AppTitle => "NoSleep",
        Key::JustNow => "только что",
        Key::SearchHint => "Поиск сабреддита (от 3 букв)",
        Key::Loading => "Загрузка…",
        Key::NoStories => "Историй не найдено",
        Key::NoStoriesHint => "Попробуйте другой сабреддит.",
        Key::TryAgain => "Повторить",
        Key::LoadMore => "Загрузить ещё",
        Key::Back => "Назад",
        Key::NoComments => "Комментариев пока нет",
        Key::OpenOnReddit => "Открыть на Reddit",
        Key::SelectStory => "Выберите историю для чтения",
        Key::Nsfw => "18+",
        Key::Spoiler => "Спойлер",
        Key::Pinned => "Закреплено",
        Key::Locked => "Закрыто",
        Key::ReportBug => "Сообщить об ошибке",
        Key::BugTitleLabel => "Заголовок",
        Key::BugDescriptionLabel => "Что произошло?",
        Key::BugTypeLabel => "Тип",
        Key::BugOpen => "Продолжить на GitHub",
        Key::BugHint => {
            "Откроется заполненный issue на GitHub. Отправляете вы его со своего аккаунта."
        }
        Key::Language => "Язык",
        Key::ErrorTitle => "Что-то пошло не так",
        Key::ErrNetwork => "Ошибка сети. Проверьте соединение и повторите.",
        Key::ErrTimeout => "Сервер слишком долго отвечает. Повторите попытку.",
        Key::ErrConnect => "Не удаётся связаться с сервером. Проверьте, что вы онлайн.",
        Key::ErrNotFound => "Здесь пусто: сабреддита или поста нет, либо он закрыт.",
        Key::ErrRateLimited => "Reddit просит не спешить. Повторите через минуту.",
        Key::ErrServer => "У Reddit неполадки. Повторите позже.",
        Key::ErrUnexpected => "Непредвиденная ошибка.",
        Key::ErrTitleEmpty => "Введите заголовок.",
        Key::ErrTitleTooShort => "Слишком короткий заголовок.",
        Key::ErrTitleTooLong => "Слишком длинный заголовок.",
        Key::ErrDescriptionEmpty => "Опишите проблему.",
        Key::ErrBugRepoInvalid => "В этой сборке отправка ошибок не настроена.",
    }
}

impl Lang {
    pub fn sort_name(self, s: SortMode) -> &'static str {
        match (self, s) {
            (Lang::En, SortMode::New) => "Newest",
            (Lang::En, SortMode::Top) => "Top rated",
            (Lang::En, SortMode::Controversial) => "Controversial",
            (Lang::En, SortMode::Hot) => "Hot",
            (Lang::Ru, SortMode::New) => "Новые",
            (Lang::Ru, SortMode::Top) => "Лучшие",
            (Lang::Ru, SortMode::Controversial) => "Спорные",
            (Lang::Ru, SortMode::Hot) => "Горячие",
        }
    }

    pub fn bug_label_name(self, l: BugLabel) -> &'static str {
        match (self, l) {
            (Lang::En, BugLabel::Bug) => "Bug",
            (Lang::En, BugLabel::Enhancement) => "Idea",
            (Lang::En, BugLabel::Documentation) => "Documentation",
            (Lang::Ru, BugLabel::Bug) => "Ошибка",
            (Lang::Ru, BugLabel::Enhancement) => "Идея",
            (Lang::Ru, BugLabel::Documentation) => "Документация",
        }
    }

    /// The one function that turns any error into text for the user.
    pub fn error_text(self, e: &AppError) -> &'static str {
        match e {
            AppError::Api(a) => match a {
                ApiError::Network { kind, .. } => self.t(match kind {
                    NetworkFailure::Timeout => Key::ErrTimeout,
                    NetworkFailure::Connect => Key::ErrConnect,
                    NetworkFailure::Other => Key::ErrNetwork,
                }),
                ApiError::NotFound => self.t(Key::ErrNotFound),
                ApiError::RateLimited => self.t(Key::ErrRateLimited),
                ApiError::Status(c) if *c >= 500 => self.t(Key::ErrServer),
                ApiError::Status(_) | ApiError::Malformed(_) => self.t(Key::ErrUnexpected),
            },
        }
    }

    pub fn form_error_text(self, e: BugReportError) -> &'static str {
        self.t(match e {
            BugReportError::TitleEmpty => Key::ErrTitleEmpty,
            BugReportError::TitleTooShort => Key::ErrTitleTooShort,
            BugReportError::TitleTooLong => Key::ErrTitleTooLong,
            BugReportError::DescriptionEmpty => Key::ErrDescriptionEmpty,
            BugReportError::RepoInvalid => Key::ErrBugRepoInvalid,
        })
    }

    /// "5m ago" / "5 мин назад". The unit words live here, with the other strings.
    pub fn time_ago_text(self, n: i64, unit: TimeUnit) -> String {
        match self {
            Lang::En => format!(
                "{n}{} ago",
                match unit {
                    TimeUnit::Min => "m",
                    TimeUnit::Hour => "h",
                    TimeUnit::Day => "d",
                    TimeUnit::Month => "mo",
                    TimeUnit::Year => "y",
                }
            ),
            Lang::Ru => format!(
                "{n} {} назад",
                match unit {
                    TimeUnit::Min => "мин",
                    TimeUnit::Hour => "ч",
                    TimeUnit::Day => "дн",
                    TimeUnit::Month => "мес",
                    TimeUnit::Year => "г",
                }
            ),
        }
    }

    pub fn comments_count(self, n: u32) -> String {
        match self {
            Lang::En => format!("{n} comment{}", if n == 1 { "" } else { "s" }),
            Lang::Ru => format!(
                "{n} {}",
                plural_ru(n, "комментарий", "комментария", "комментариев")
            ),
        }
    }

    pub fn more_replies(self, n: u32) -> String {
        match self {
            Lang::En => format!(
                "{n} more {} on Reddit",
                if n == 1 { "reply" } else { "replies" }
            ),
            Lang::Ru => format!(
                "ещё {n} {} на Reddit",
                plural_ru(n, "ответ", "ответа", "ответов")
            ),
        }
    }
}

/// Russian plural: 1 (but not 11), 2-4 (but not 12-14), everything else.
pub fn plural_ru(n: u32, one: &'static str, few: &'static str, many: &'static str) -> &'static str {
    let (m10, m100) = (n % 10, n % 100);
    if m10 == 1 && m100 != 11 {
        one
    } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
        few
    } else {
        many
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn russian_plurals() {
        let f = |n| Lang::Ru.comments_count(n);
        assert_eq!(f(1), "1 комментарий");
        assert_eq!(f(2), "2 комментария");
        assert_eq!(f(5), "5 комментариев");
        assert_eq!(f(11), "11 комментариев");
        assert_eq!(f(12), "12 комментариев");
        assert_eq!(f(21), "21 комментарий");
        assert_eq!(f(22), "22 комментария");
        assert_eq!(f(0), "0 комментариев");
        assert_eq!(f(111), "111 комментариев");
    }

    #[test]
    fn english_plurals() {
        assert_eq!(Lang::En.comments_count(1), "1 comment");
        assert_eq!(Lang::En.comments_count(0), "0 comments");
        assert_eq!(Lang::En.more_replies(1), "1 more reply on Reddit");
        assert_eq!(Lang::En.more_replies(7), "7 more replies on Reddit");
    }

    #[test]
    fn network_failures_read_differently() {
        let text = |kind| {
            Lang::En.error_text(&AppError::Api(ApiError::Network {
                kind,
                detail: String::new(),
            }))
        };
        let (t, c, o) = (
            text(NetworkFailure::Timeout),
            text(NetworkFailure::Connect),
            text(NetworkFailure::Other),
        );
        assert!(t != c && c != o && t != o);
    }

    #[test]
    fn every_error_has_text_in_every_language() {
        let errs = [
            ApiError::Network {
                kind: NetworkFailure::Other,
                detail: "x".into(),
            },
            ApiError::NotFound,
            ApiError::RateLimited,
            ApiError::Status(500),
            ApiError::Status(400),
            ApiError::Malformed("x".into()),
        ];
        for lang in Lang::ALL {
            for e in &errs {
                assert!(!lang.error_text(&AppError::Api(e.clone())).is_empty());
            }
        }
    }

    #[test]
    fn locale_tags() {
        assert_eq!(Lang::from_tag("ru-RU"), Lang::Ru);
        assert_eq!(Lang::from_tag("RU"), Lang::Ru);
        assert_eq!(Lang::from_tag("en-US"), Lang::En);
        assert_eq!(Lang::from_tag("de"), Lang::En);
    }
}
