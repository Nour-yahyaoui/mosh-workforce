//! Poison-tolerant locking for the in-memory state.
//!
//! A panic while a lock was held poisons that mutex for every later caller. None of the
//! state behind these locks is transactional, so the honest response is to keep serving
//! and log the recovery rather than turn one panic into a permanently dead component.

use std::sync::{Mutex, MutexGuard};

/// Lock `mutex`, recovering the inner value if an earlier holder panicked.
/// The guard borrows the mutex, not the label, so the lifetime is tied to `mutex` only.
pub fn lock<'a, T>(mutex: &'a Mutex<T>, what: &str) -> MutexGuard<'a, T> {
    mutex.lock().unwrap_or_else(|poisoned| {
        log::error!("{what} mutex was poisoned by an earlier panic; recovering");
        poisoned.into_inner()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_a_poisoned_mutex() {
        let mutex = Mutex::new(7);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = mutex.lock().expect("fresh mutex");
            panic!("simulated failure while holding the lock");
        }));
        assert!(mutex.lock().is_err(), "the mutex should now be poisoned");
        assert_eq!(*lock(&mutex, "test state"), 7, "value survives poisoning");
    }
}
