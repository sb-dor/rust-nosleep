//! Tiny publish/subscribe cell that every controller is built on.
//!
//! A controller publishes states; it does not know who listens. Listeners are called
//! synchronously on every `set`. Single-threaded by design (`Rc`): UI runtimes are.

use crate::error::AppError;
use std::cell::RefCell;
use std::rc::Rc;

pub type Listener<S> = Rc<dyn Fn(&S)>;

pub struct StateCell<S: Clone> {
    state: RefCell<S>,
    listeners: RefCell<Vec<Listener<S>>>,
}

impl<S: Clone> StateCell<S> {
    pub fn new(initial: S) -> Self {
        Self {
            state: RefCell::new(initial),
            listeners: RefCell::new(Vec::new()),
        }
    }

    pub fn get(&self) -> S {
        self.state.borrow().clone()
    }

    /// Publishes the next state to every listener.
    pub fn set(&self, next: S) {
        *self.state.borrow_mut() = next.clone();
        // Clone the list first: a listener may subscribe or set state re-entrantly.
        let listeners: Vec<Listener<S>> = self.listeners.borrow().clone();
        for l in listeners {
            l(&next);
        }
    }

    pub fn subscribe(&self, listener: impl Fn(&S) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(listener));
    }
}

/// The one funnel for a failed action (the Rust form of the rules' `handle`). The body of
/// a controller does not catch: it passes the action here. Every failure, expected or
/// not, reaches the observer FIRST; the controller then sets its `Error` state from the
/// returned `AppError` and always ends with `Idle` (the "done" step).
pub async fn handle<T>(
    action: impl std::future::Future<Output = Result<T, crate::error::ApiError>>,
) -> Result<T, AppError> {
    action.await.map_err(|e| {
        let error = AppError::from(e);
        observe(&error);
        error
    })
}

/// Where every handled error goes first (the "observer"). Expected failures only reach
/// the log; unexpected ones are also what a crash reporter would receive.
pub fn observe(error: &AppError) {
    if error.is_expected() {
        tracing::warn!(%error, "expected failure");
    } else {
        tracing::error!(%error, "unexpected failure");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ApiError;
    use futures::executor::block_on;

    #[test]
    fn handle_passes_success_and_maps_failure() {
        let ok = block_on(handle(async { Ok::<_, ApiError>(7) }));
        assert_eq!(ok, Ok(7));
        let err = block_on(handle(async { Err::<(), _>(ApiError::NotFound) }));
        assert_eq!(err, Err(AppError::Api(ApiError::NotFound)));
    }
}
