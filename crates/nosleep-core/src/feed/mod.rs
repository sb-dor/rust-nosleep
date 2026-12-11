//! Feed feature: `data` (repository), `controller` (state machine and its states).
//! The UI should import only the controller and its state.

mod controller;
mod data;

pub use controller::{FeedController, FeedData, FeedState};
pub use data::{FeedRepository, FeedRepositoryImpl};
