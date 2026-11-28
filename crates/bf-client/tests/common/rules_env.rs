//! `BF_RULES` is one variable for the whole test process, and the game data read it when they
//! load (`GameData::load`). The tests of one binary run in parallel: every test of a binary
//! that sets it, and every other test there that loads the data, holds this lock for its whole
//! run, and sets the rules through it. The variable goes away when the guard drops.

use std::sync::{Mutex, MutexGuard};

static LOCK: Mutex<()> = Mutex::new(());

pub struct RulesEnv {
    _lock: MutexGuard<'static, ()>,
}

/// Holds the lock, with `BF_RULES` unset, until the guard drops.
pub fn rules_env() -> RulesEnv {
    let lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: only the holder of the lock touches the variable, and the data load reads it
    // under the same lock.
    unsafe { std::env::remove_var("BF_RULES") };
    RulesEnv { _lock: lock }
}

impl RulesEnv {
    /// Sets `BF_RULES` to `rules` from here on (unset when empty).
    pub fn set(&self, rules: &str) {
        // SAFETY: as above; this guard holds the lock.
        unsafe {
            if rules.is_empty() {
                std::env::remove_var("BF_RULES");
            } else {
                std::env::set_var("BF_RULES", rules);
            }
        }
    }
}

impl Drop for RulesEnv {
    fn drop(&mut self) {
        // SAFETY: as above; the lock is still held here.
        unsafe { std::env::remove_var("BF_RULES") };
    }
}
