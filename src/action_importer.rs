//! Halo Action Importer's own rules for a file of actions, run on rows held in memory. The app's
//! lines are in [`processor`]; [`stand_ins`] has what takes the place of its files, clock and
//! network. The tests hold them to copies of the app's files and to a run of the app.

pub(crate) mod action_object;
pub(crate) mod client;
pub(crate) mod file;
mod format;
pub(crate) mod processor;
pub(crate) mod stand_ins;
#[cfg(test)]
mod tests;

use std::pin;
use std::task::{Context, Poll, Waker};

use action_object::{ActionId, ActionObject};
use client::{ActionClient, Post, Trouble};
use processor::{ProcessConfig, ProcessingStats, Run};
use stand_ins::Cache;

/// What importing one file came to.
#[derive(Debug)]
pub(crate) struct Import {
    /// The app's own account of it.
    pub stats: ProcessingStats,
    /// Every post, in order, with Halo's reply.
    pub posts: Vec<Post>,
    /// The ids that joined the cache, one entry for each time some did.
    pub recorded: Vec<Vec<ActionId>>,
}

/// Imports `actions` in batches of `batch_size`, starting with the ids in `known` cached. `None` if
/// the import stops to wait for something, which nothing here does.
pub(crate) fn import(
    actions: &[ActionObject],
    known: &[ActionId],
    batch_size: usize,
    trouble: Trouble,
) -> Option<Import> {
    let client = ActionClient::new(trouble);
    let cache = Cache::default();
    let config = ProcessConfig {
        action_client: Some(&client),
        cache: &cache,
        only_parse: false,
        batch_size,
    };
    let mut run = Run::new(config, known.iter().copied().collect(), 1);
    let rows = actions.iter().cloned().map(Ok);
    let stats = {
        let import = pin::pin!(run.process_actions("actions.csv", rows, actions.len(), 1));
        // The stand-in client answers at once, so one poll plays the whole import.
        match import.poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(stats) => stats,
            Poll::Pending => return None,
        }
    };
    Some(Import {
        stats,
        posts: client.into_posts(),
        recorded: cache.into_recorded(),
    })
}
