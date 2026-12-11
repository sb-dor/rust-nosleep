//! Article feature: load a post with its flattened comments by id.

mod controller;
mod data;

pub use controller::{ArticleController, ArticleData, ArticleState};
pub use data::{ArticleRepository, ArticleRepositoryImpl};
