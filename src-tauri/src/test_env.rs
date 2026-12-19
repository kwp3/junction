//! Test-only helper for tests that read or change process environment
//! variables (USERNAME, APPDATA, ...).
//!
//! `cargo test` runs tests on parallel threads that share one process
//! environment, so a test that sets `USERNAME` can have it overwritten by
//! another test before it reads it back (release run 50539338566, attempt 1).
//! Every test that sets an environment variable, or calls code that reads one
//! that another test sets, holds an [`EnvGuard`] for its whole body. The guard
//! runs those tests one at a time and puts the saved values back when it is
//! dropped, including when the test panics. See docs/decisions.md.

use std::ffi::OsString;
use std::sync::{Mutex, MutexGuard};

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Holds the environment lock and the values to restore on drop.
pub(crate) struct EnvGuard {
    saved: Vec<(&'static str, Option<OsString>)>,
    // `Drop::drop` restores `saved` before any field is dropped, so the lock
    // is released only after the environment has been put back.
    _lock: MutexGuard<'static, ()>,
}

/// Takes the environment lock, saves the current value of every variable in
/// `vars`, then sets each one. Pass an empty slice to only take the lock
/// (for tests that read the environment without changing it).
pub(crate) fn set_env(vars: &[(&'static str, &str)]) -> EnvGuard {
    // A test that panics poisons the lock, but its guard has already restored
    // the environment, so the next test can carry on.
    let lock = ENV_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let saved = vars
        .iter()
        .map(|(name, _)| (*name, std::env::var_os(name)))
        .collect();
    for (name, value) in vars {
        std::env::set_var(name, value);
    }
    EnvGuard { saved, _lock: lock }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (name, value) in self.saved.iter().rev() {
            match value {
                Some(v) => std::env::set_var(name, v),
                None => std::env::remove_var(name),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_guard_restores_and_unlocks_after_a_panicking_test() {
        // A variable no other test uses, unset before and after.
        const VAR: &str = "JUNCTION_ENV_GUARD_PROBE";
        let result = std::panic::catch_unwind(|| {
            let _env = set_env(&[(VAR, "set by a test that then fails")]);
            assert_eq!(std::env::var(VAR).unwrap(), "set by a test that then fails");
            panic!("simulated test failure");
        });
        assert!(result.is_err());
        // The lock was poisoned by the panic but can be taken again, and the
        // variable is back to unset.
        let _env = set_env(&[]);
        assert_eq!(std::env::var_os(VAR), None);
    }
}
