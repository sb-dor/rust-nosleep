//! Subreddit "search": the box takes a subreddit name. Pure rules, no timers (the UI
//! owns the 1 s debounce and uses `StaleGuard` to drop answers to old input).

use std::cell::Cell;

pub const DEFAULT_SUBREDDIT: &str = "nosleep";
pub const MIN_QUERY_LEN: usize = 3;
pub const DEBOUNCE_MS: u64 = 1000;

/// Subreddit to show for what the user typed: `r/Name`, `/r/Name` and `Name` are the
/// same; fewer than 3 characters, or characters Reddit does not allow, mean the default.
pub fn effective_subreddit(input: &str) -> String {
    let t = input.trim().trim_start_matches('/');
    let t = t
        .strip_prefix("r/")
        .or_else(|| t.strip_prefix("R/"))
        .unwrap_or(t);
    let valid = t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if t.chars().count() < MIN_QUERY_LEN || !valid || t.len() > 64 {
        DEFAULT_SUBREDDIT.to_owned()
    } else {
        t.to_owned()
    }
}

/// Hands out tickets; only the newest ticket is "current". A slow answer to old input
/// checks `is_current` before it is allowed to touch the screen.
#[derive(Default)]
pub struct StaleGuard(Cell<u64>);

impl StaleGuard {
    pub fn next(&self) -> u64 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
    pub fn is_current(&self, ticket: u64) -> bool {
        self.0.get() == ticket
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_or_invalid_input_means_default() {
        for s in ["", "ab", "  a ", "a b c", "no-sleep", "ü ü ü"] {
            assert_eq!(effective_subreddit(s), "nosleep", "{s:?}");
        }
    }

    #[test]
    fn prefixes_and_spaces_are_normalised() {
        assert_eq!(effective_subreddit("  r/Horror "), "Horror");
        assert_eq!(effective_subreddit("/r/creepy_pasta"), "creepy_pasta");
        assert_eq!(effective_subreddit("TIFU"), "TIFU");
    }

    #[test]
    fn only_newest_ticket_is_current() {
        let g = StaleGuard::default();
        let a = g.next();
        let b = g.next();
        assert!(!g.is_current(a));
        assert!(g.is_current(b));
    }
}
