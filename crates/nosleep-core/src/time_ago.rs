//! "5h ago" style relative time. `now` is injected (see `Clock`), so it is testable.

use crate::i18n::Lang;

/// Time source. The UI crate may supply a platform clock; tests supply a fixed one.
pub trait Clock {
    fn now_utc(&self) -> i64;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now_utc(&self) -> i64 {
        use web_time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }
}

pub fn time_ago(lang: Lang, now: i64, then: i64) -> String {
    let secs = (now - then).max(0);
    let (n, unit) = match secs {
        0..=59 => return lang.just_now().to_owned(),
        60..=3_599 => (secs / 60, Unit::Min),
        3_600..=86_399 => (secs / 3_600, Unit::Hour),
        86_400..=2_591_999 => (secs / 86_400, Unit::Day),
        2_592_000..=31_103_999 => (secs / 2_592_000, Unit::Month),
        _ => (secs / 31_104_000, Unit::Year),
    };
    match lang {
        Lang::En => format!(
            "{n}{} ago",
            match unit {
                Unit::Min => "m",
                Unit::Hour => "h",
                Unit::Day => "d",
                Unit::Month => "mo",
                Unit::Year => "y",
            }
        ),
        Lang::Ru => format!(
            "{n} {} назад",
            match unit {
                Unit::Min => "мин",
                Unit::Hour => "ч",
                Unit::Day => "дн",
                Unit::Month => "мес",
                Unit::Year => "г",
            }
        ),
    }
}

enum Unit {
    Min,
    Hour,
    Day,
    Month,
    Year,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_buckets() {
        let now = 10_000_000;
        assert_eq!(time_ago(Lang::En, now, now - 10), "just now");
        assert_eq!(time_ago(Lang::En, now, now - 5 * 60), "5m ago");
        assert_eq!(time_ago(Lang::En, now, now - 3 * 3600), "3h ago");
        assert_eq!(time_ago(Lang::En, now, now - 2 * 86_400), "2d ago");
        assert_eq!(time_ago(Lang::En, now, now - 90 * 86_400), "3mo ago");
        assert_eq!(time_ago(Lang::En, now, now - 800 * 86_400), "2y ago");
    }

    #[test]
    fn russian_and_future_times() {
        let now = 10_000_000;
        assert_eq!(time_ago(Lang::Ru, now, now - 3 * 3600), "3 ч назад");
        assert_eq!(time_ago(Lang::Ru, now, now - 20), "только что");
        assert_eq!(
            time_ago(Lang::Ru, now, now + 999),
            "только что",
            "clock skew is not negative"
        );
    }
}
