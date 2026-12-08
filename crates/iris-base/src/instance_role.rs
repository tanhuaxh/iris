//! Whether this process is an extra window started with `--new-window` next to an
//! already running Iris. Extra windows leave state shared with the first window
//! (`queue.json`, the `settings.conf` shutdown baseline) alone, because those files
//! are last-writer-wins and one process would overwrite the other's changes.

use std::sync::atomic::{AtomicBool, Ordering};

static SECONDARY: AtomicBool = AtomicBool::new(false);

/// Call once at startup, before the player model is built.
pub fn mark_secondary() {
    SECONDARY.store(true, Ordering::Relaxed);
}

pub fn is_secondary() -> bool {
    SECONDARY.load(Ordering::Relaxed)
}
