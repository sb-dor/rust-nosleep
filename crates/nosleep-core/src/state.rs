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

/// Where every handled error goes first (the "observer"). Expected failures only reach
/// the log; unexpected ones are also what a crash reporter would receive.
pub fn observe(error: &AppError) {
    if error.is_expected() {
        tracing::warn!(%error, "expected failure");
    } else {
        tracing::error!(%error, "unexpected failure");
    }
}
