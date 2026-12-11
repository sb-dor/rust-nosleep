//! Feed feature: `models` (state), `data` (repository), `controller`.
//! The UI should import only the controller and its state.

mod controller;
mod data;

pub use controller::{FeedController, FeedData, FeedState};
pub use data::{FeedRepository, FeedRepositoryImpl};
