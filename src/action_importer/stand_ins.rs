//! What takes the place of the app's log, clock and cache files, under the names its lines use.

use std::cell::RefCell;
use std::time::Duration;

use super::action_object::ActionId;

/// Checks a log line's parts and prints nothing.
macro_rules! log_line {
    ($($part:tt)*) => {{
        let _ = format_args!($($part)*);
    }};
}
pub(crate) use log_line as error;
pub(crate) use log_line as info;
pub(crate) use log_line as warn;

/// A clock that stands still: the standard one panics in a browser, and the app's times only go to
/// its log.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Instant;

impl Instant {
    /// The one moment there is.
    pub(crate) fn now() -> Self {
        Self
    }

    /// No time at all.
    #[expect(clippy::unused_self, reason = "called as the standard library's is")]
    pub(crate) fn elapsed(self) -> Duration {
        Duration::ZERO
    }
}

/// The cache of imported ids, in memory where the app has a file.
#[derive(Debug, Default)]
pub(crate) struct Cache {
    recorded: RefCell<Vec<Vec<ActionId>>>,
}

impl Cache {
    /// Appends posted action ids.
    ///
    /// # Errors
    ///
    /// When an id is not a number or the cache is being read.
    pub(crate) fn record_imported(&self, ids: &[String]) -> anyhow::Result<()> {
        let ids: Result<_, _> = ids.iter().map(|id| id.parse().map(ActionId::new)).collect();
        self.recorded.try_borrow_mut()?.push(ids?);
        Ok(())
    }

    /// The ids of each append, in order.
    pub(crate) fn into_recorded(self) -> Vec<Vec<ActionId>> {
        self.recorded.into_inner()
    }
}
