//! UI-free core of NoSleep.
//!
//! Nothing in this crate knows about a GUI toolkit. The UI crate only talks to the
//! controllers (`feed`, `article`), the `bug_report` form logic, `search` and the models; repositories and the
//! HTTP client are wired together at startup (see `dependencies`).

pub mod article;
pub mod bug_report;
pub mod dependencies;
pub mod error;
pub mod feed;
pub mod i18n;
pub mod markdown;
pub mod models;
pub mod reddit;
pub mod search;
pub mod state;
pub mod time_ago;

pub use error::{ApiError, AppError};
