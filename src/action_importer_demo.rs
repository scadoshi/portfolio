//! The scenes of the Halo Action Importer page's demo: a batch, a missing ticket and a timeout,
//! beside the lines of the app that run them. What a step shows comes from running the app's own
//! rules on the scene's rows. The rows and the cached ids are made up, and Halo is a stand-in.

use std::sync::LazyLock;

use crate::action_importer::action_object::{ActionId, ActionObject};
use crate::action_importer::client::{Post, Reply, Trouble};
use crate::action_importer::{self, Import};
use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;

/// How many rows a scene's file has.
pub(crate) const ROWS: usize = 6;

/// How long a step's motion takes at most, in milliseconds: Halo's reply waits 620 for the tiles
/// and fades in for 240. `.importer-reply` in main.css says the same.
const MOVING: u32 = 860;

/// The ids in the cache when a scene starts.
const CACHED: [ActionId; 2] = [ActionId::new(9002), ActionId::new(9005)];

/// Where a batch is sent, and what follows.
static POST: Excerpt = Excerpt {
    file: "post_batch in processor.rs",
    lang: "rust",
    code: "async fn post_batch(&mut self, sheet: &mut Sheet, label: &str, remaining_rows: usize) {
    sheet.log_pending_skips();
    let batch = std::mem::take(&mut sheet.batch);
    // ...
    match client.post_action_objects(&batch).await {
        Ok(()) => {
            // ...
            record_imported(self.config.cache, &mut self.existing_ids, &batch);
        }
        Err(e) => {
            // ...
            let outcome =
                settle_failed_batch(client, batch, e, &mut self.missing_tickets, label).await;
            // ...
            sheet.failed.extend(outcome.failed);
        }
    }
    // ...
}",
};

/// How a missing ticket is found.
static RETRY: Excerpt = Excerpt {
    file: "retry_by_ticket_groups in processor.rs",
    lang: "rust",
    code: "for action in batch {
    ticket_groups
        .entry(action.ticket_id)
        .or_default()
        .push(action);
}
// ...
for (ticket_id, actions) in ticket_groups {
    match client.post_action_objects(&actions).await {
        Ok(()) => {
            result.imported_actions.extend(actions);
        }
        Err(PostError::TicketNotFound { .. }) => {
            result.missing_tickets.insert(ticket_id);
            // ...
        }
        // ...
    }
}
// ...
result",
};

/// Which failed batches are sent again.
static SETTLE: Excerpt = Excerpt {
    file: "settle_failed_batch in processor.rs",
    lang: "rust",
    code: "let not_found = matches!(error, PostError::TicketNotFound { .. });
// ...
if not_found && batch_len > 1 {
    // ...
    let search_result = retry_by_ticket_groups(client, batch).await;
    // ...
}

// Not a 404, or a batch of one.
let mut failed = Vec::new();
for action in batch {
    // ...
    failed.push(FailedAction {
        action,
        error_type: error.error_type().to_string(),
    });
}",
};

/// A box on the stage that holds tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Zone {
    /// The file, a slot for each row.
    File,
    /// The batch being filled.
    Batch,
    /// Halo.
    Halo,
    /// retry.csv.
    Retry,
}

/// What has become of an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// Nothing yet.
    Waiting,
    /// Its id was in the cache, so it stays in the file.
    Skipped,
    /// Halo took it. The page draws the kit's check.
    Imported,
    /// Halo did not take it, with the error type retry.csv has. The page draws the kit's x.
    Failed(String),
}

/// A row of the file, on its way.
#[derive(Clone, Debug)]
pub(crate) struct Tile {
    /// The action it stands for.
    pub action: ActionObject,
    /// The box it is in.
    pub zone: Zone,
    /// Its slot there, counted from 0.
    pub slot: usize,
    /// What has become of it.
    pub state: State,
}

/// A ticket's actions waiting in the batch to be posted alone, in neighboring slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Group {
    /// The ticket they share.
    pub ticket: u32,
    /// The first one's slot.
    pub first: usize,
    /// The last one's slot.
    pub last: usize,
}

/// The list beside Halo, which a scene has one of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shelf {
    /// The ids that are in the cache.
    Cache,
    /// The actions that failed.
    Retry,
}

impl Shelf {
    /// Its label.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Cache => "Cache of imported ids",
            Self::Retry => "retry.csv",
        }
    }
}

/// What the stage holds once a step has played.
#[derive(Clone, Debug)]
pub(crate) struct Stage {
    /// The list on show beside Halo.
    pub shelf: Shelf,
    /// A tile for each row, in the file's order.
    pub tiles: Vec<Tile>,
    /// What Halo has just answered.
    pub reply: Option<Reply>,
    /// The cached ids, in the order they came.
    pub cache: Vec<ActionId>,
    /// The cached ids that rows of the file were just found under.
    pub matched: Vec<ActionId>,
    /// The groups still to be posted.
    pub groups: Vec<Group>,
    /// The slots in Halo that hold a question mark: it may have stored those actions.
    pub doubted: Vec<usize>,
}

impl Stage {
    /// Halo's reply as the page shows it, empty while there is none.
    pub(crate) fn reply_words(&self) -> &'static str {
        match self.reply {
            None => "",
            Some(Reply::Accepted) => "accepted",
            Some(Reply::NotFound) => "404 not found",
            Some(Reply::Timeout) => "504 timeout",
        }
    }

    /// Moves the tiles of `ids` to `zone`, each to the first slot there that is free.
    fn place(&mut self, ids: &[ActionId], zone: Zone, state: Option<&State>) {
        for id in ids {
            let free = (0..ROWS).find(|slot| {
                let mut tiles = self.tiles.iter();
                let held = tiles.any(|tile| tile.zone == zone && tile.slot == *slot);
                !held && (zone != Zone::Halo || !self.doubted.contains(slot))
            });
            let tile = self.tiles.iter_mut().find(|t| t.action.action_id() == *id);
            if let (Some(slot), Some(tile)) = (free, tile) {
                tile.zone = zone;
                tile.slot = slot;
                if let Some(state) = state {
                    tile.state = state.clone();
                }
            }
        }
    }

    /// The tiles of `ids`.
    fn tiles_of(&self, ids: &[ActionId]) -> impl Iterator<Item = &Tile> {
        let holds = |tile: &&Tile| ids.contains(&tile.action.action_id());
        self.tiles.iter().filter(holds)
    }

    /// The group that a post still to be sent makes in the batch.
    fn group(&self, post: &Post) -> Option<Group> {
        let slots = || self.tiles_of(&post.ids).map(|tile| tile.slot);
        Some(Group {
            ticket: self.tiles_of(&post.ids).next()?.action.ticket_id,
            first: slots().min()?,
            last: slots().max()?,
        })
    }
}

/// Something the import does in a step. What it does it to comes from the run.
#[derive(Clone, Copy, Debug)]
enum Act {
    /// The rows with a cached id are left out.
    Skip,
    /// The next post's actions go into the batch.
    Fill,
    /// The next post goes to Halo, and is answered.
    Send,
    /// The batch comes back, a group for each post still to be sent.
    Regroup,
    /// The last post's actions may be in Halo.
    Doubt,
    /// The last post's actions go to retry.csv.
    Fail,
    /// The ids Halo took join the cache.
    Record,
    /// Halo's reply is over.
    Hush,
}

/// A scene's import while its steps are taken from it.
#[derive(Debug)]
struct Playback {
    import: Import,
    /// How many of its posts have been sent.
    sent: usize,
    /// How many times ids have joined the cache.
    recorded: usize,
    stage: Stage,
}

impl Playback {
    /// Runs the scene's import, with its stage as it is before the first step.
    fn new(scene: &Scene) -> Option<Self> {
        let actions = scene.rows.map(|(id, ticket_id)| ActionObject {
            ticket_id,
            action_id: ActionId::new(id),
        });
        let import = action_importer::import(&actions, &CACHED, scene.batch_size, scene.trouble)?;
        let tile = |(slot, action)| Tile {
            action,
            zone: Zone::File,
            slot,
            state: State::Waiting,
        };
        Some(Self {
            import,
            sent: 0,
            recorded: 0,
            stage: Stage {
                shelf: scene.shelf,
                tiles: actions.into_iter().enumerate().map(tile).collect(),
                reply: None,
                cache: CACHED.to_vec(),
                matched: Vec::new(),
                groups: Vec::new(),
                doubted: Vec::new(),
            },
        })
    }

    /// The actions of the last post sent.
    fn last_sent(&self) -> Vec<ActionId> {
        let last = self.sent.checked_sub(1);
        let post = last.and_then(|last| self.import.posts.get(last));
        post.map_or_else(Vec::new, |post| post.ids.clone())
    }

    /// Plays one act on the stage.
    fn act(&mut self, act: Act) {
        let stage = &mut self.stage;
        match act {
            Act::Skip => {
                for tile in &mut stage.tiles {
                    let id = tile.action.action_id();
                    if !self.import.posts.iter().any(|post| post.ids.contains(&id)) {
                        tile.state = State::Skipped;
                        stage.matched.push(id);
                    }
                }
            }
            Act::Fill => {
                if let Some(post) = self.import.posts.get(self.sent) {
                    stage.place(&post.ids, Zone::Batch, None);
                }
            }
            Act::Send => {
                if let Some(post) = self.import.posts.get(self.sent) {
                    let taken = (post.reply == Reply::Accepted).then_some(State::Imported);
                    stage.place(&post.ids, Zone::Halo, taken.as_ref());
                    stage.reply = Some(post.reply);
                    self.sent = self.sent.saturating_add(1);
                    if !stage.groups.is_empty() {
                        stage.groups.remove(0);
                    }
                }
            }
            Act::Regroup => {
                let left = self.import.posts.iter().skip(self.sent);
                for post in left.clone() {
                    stage.place(&post.ids, Zone::Batch, None);
                }
                stage.groups = left.filter_map(|post| stage.group(post)).collect();
            }
            Act::Doubt => {
                let ids = self.last_sent();
                let slots = self.stage.tiles_of(&ids).map(|tile| tile.slot);
                self.stage.doubted = slots.collect();
            }
            Act::Fail => {
                let ids = self.last_sent();
                for failed in &self.import.stats.failed {
                    let id = failed.action.action_id();
                    if ids.contains(&id) {
                        let failure = State::Failed(failed.error_type.clone());
                        self.stage.place(&[id], Zone::Retry, Some(&failure));
                    }
                }
            }
            Act::Record => {
                if let Some(ids) = self.import.recorded.get(self.recorded) {
                    stage.cache.extend(ids);
                    self.recorded = self.recorded.saturating_add(1);
                }
            }
            Act::Hush => stage.reply = None,
        }
    }
}

/// A step as it is written down.
#[derive(Debug)]
struct Beat {
    /// How long it stays up, in milliseconds.
    time: u32,
    words: &'static str,
    code: &'static Excerpt,
    /// The line that runs, by how it starts and which of the lines that start so it is.
    line: (&'static str, usize),
    acts: &'static [Act],
}

/// One step of a scene.
#[derive(Debug)]
pub(crate) struct Step {
    /// How long it stays up, in milliseconds.
    pub time: u32,
    /// What is said while it plays.
    pub words: &'static str,
    /// The function on show.
    pub code: &'static Excerpt,
    /// The index of the line that runs.
    pub line: Option<usize>,
    /// What the stage holds once the step has played.
    pub stage: Stage,
}

/// A scene: what it is called, the file it imports and how it goes.
#[derive(Debug)]
struct Scene {
    heading: Heading,
    /// The file's rows, each an action id and its ticket.
    rows: [(u64, u32); ROWS],
    batch_size: usize,
    trouble: Trouble,
    shelf: Shelf,
    beats: &'static [Beat],
}

static SCENES: [Scene; 3] = [
    Scene {
        heading: Heading {
            name: "A batch",
            summary: "Rows go to Halo in batches, and known ids are left out.",
        },
        rows: [
            (9001, 4102),
            (9002, 4102),
            (9003, 4107),
            (9004, 4115),
            (9005, 4115),
            (9006, 4120),
        ],
        batch_size: 6,
        trouble: Trouble::None,
        shelf: Shelf::Cache,
        beats: &[
            Beat {
                time: 2200,
                words: "Six rows, one action each.",
                code: &POST,
                line: ("async fn post_batch", 0),
                acts: &[],
            },
            Beat {
                time: 2700,
                words: "Two ids are already in the cache, so those rows are skipped.",
                code: &POST,
                line: ("sheet.log_pending", 0),
                acts: &[Act::Skip],
            },
            Beat {
                time: 2200,
                words: "The other four make one batch.",
                code: &POST,
                line: ("let batch", 0),
                acts: &[Act::Fill],
            },
            Beat {
                time: 2500,
                words: "One request takes them all to Halo.",
                code: &POST,
                line: ("match client", 0),
                acts: &[Act::Send],
            },
            Beat {
                time: 3000,
                words: "Their ids join the cache, so a second run skips them too.",
                code: &POST,
                line: ("record_imported", 0),
                acts: &[Act::Record],
            },
        ],
    },
    Scene {
        heading: Heading {
            name: "A missing ticket",
            summary: "One missing ticket fails only its own actions.",
        },
        rows: [
            (9011, 4102),
            (9012, 4115),
            (9013, 4107),
            (9014, 4102),
            (9015, 4115),
            (9016, 4102),
        ],
        batch_size: 6,
        trouble: Trouble::MissingTicket(4107),
        shelf: Shelf::Retry,
        beats: &[
            Beat {
                time: 2000,
                words: "Six new actions, for three tickets.",
                code: &POST,
                line: ("async fn post_batch", 0),
                acts: &[],
            },
            Beat {
                time: 1700,
                words: "All six make one batch.",
                code: &POST,
                line: ("let batch", 0),
                acts: &[Act::Fill],
            },
            Beat {
                time: 2900,
                words: "Halo answers 404. One of the tickets is missing.",
                code: &POST,
                line: ("match client", 0),
                acts: &[Act::Send],
            },
            Beat {
                time: 2900,
                words: "To find which one, they regroup by ticket.",
                code: &RETRY,
                line: (".push(action)", 0),
                acts: &[Act::Hush, Act::Regroup],
            },
            Beat {
                time: 2400,
                words: "Each group is posted alone. Ticket 4102 goes in.",
                code: &RETRY,
                line: ("result.imported_actions", 0),
                acts: &[Act::Send],
            },
            Beat {
                time: 2200,
                words: "Ticket 4107 gets the 404.",
                code: &RETRY,
                line: ("match client", 0),
                acts: &[Act::Send],
            },
            Beat {
                time: 2500,
                words: "It is the missing one, and it fails alone.",
                code: &RETRY,
                line: ("result.missing_tickets", 0),
                acts: &[Act::Fail],
            },
            Beat {
                time: 2300,
                words: "Ticket 4115 still goes in.",
                code: &RETRY,
                line: ("result.imported_actions", 0),
                acts: &[Act::Send],
            },
            Beat {
                time: 2700,
                words: "Recovered 5 of 6.",
                code: &RETRY,
                line: ("result", 2),
                acts: &[Act::Record, Act::Hush],
            },
        ],
    },
    Scene {
        heading: Heading {
            name: "A timeout",
            summary: "A batch that may have been stored is never sent twice.",
        },
        rows: [
            (9021, 4102),
            (9022, 4107),
            (9023, 4107),
            (9024, 4115),
            (9025, 4115),
            (9026, 4120),
        ],
        batch_size: 3,
        trouble: Trouble::FirstPostTimesOut,
        shelf: Shelf::Retry,
        beats: &[
            Beat {
                time: 2000,
                words: "This file goes in batches of three.",
                code: &POST,
                line: ("async fn post_batch", 0),
                acts: &[],
            },
            Beat {
                time: 1700,
                words: "The first three make a batch.",
                code: &POST,
                line: ("let batch", 0),
                acts: &[Act::Fill],
            },
            Beat {
                time: 2900,
                words: "Halo answers 504, a timeout. It may have stored them anyway.",
                code: &POST,
                line: ("match client", 0),
                acts: &[Act::Send],
            },
            Beat {
                time: 2600,
                words: "It is not a 404, so the batch is never sent again.",
                code: &SETTLE,
                line: ("if not_found", 0),
                acts: &[Act::Doubt],
            },
            Beat {
                time: 2700,
                words: "Its actions go to retry.csv.",
                code: &SETTLE,
                line: ("failed.push", 0),
                acts: &[Act::Fail, Act::Hush],
            },
            Beat {
                time: 1700,
                words: "The next batch still goes.",
                code: &POST,
                line: ("let batch", 0),
                acts: &[Act::Fill],
            },
            Beat {
                time: 2400,
                words: "These three are imported.",
                code: &POST,
                line: ("Ok(())", 0),
                acts: &[Act::Send],
            },
            Beat {
                time: 3000,
                words: "Look for the first three in Halo before running retry.csv.",
                code: &POST,
                line: ("sheet.failed.extend", 0),
                acts: &[Act::Record, Act::Hush],
            },
        ],
    },
];

/// Every scene's steps, each played on from the one before.
static STEPS: LazyLock<Vec<Vec<Step>>> = LazyLock::new(|| {
    let play = |scene: &Scene| {
        let mut playback = Playback::new(scene)?;
        let steps = scene.beats.iter().map(|beat| {
            playback.stage.matched.clear();
            for act in beat.acts {
                playback.act(*act);
            }
            let (text, nth) = beat.line;
            Step {
                time: beat.time,
                words: beat.words,
                code: beat.code,
                line: beat.code.line(text, nth),
                stage: playback.stage.clone(),
            }
        });
        Some(steps.collect())
    };
    SCENES.iter().filter_map(play).collect()
});

/// The demo's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActionImporter {}

impl ActionImporter {
    /// A step of a scene, each counted from 0.
    pub(crate) fn step(scene: usize, step: usize) -> Option<&'static Step> {
        STEPS.get(scene)?.get(step)
    }

    /// Everything that is said.
    pub(crate) fn words() -> Vec<String> {
        let steps = STEPS.iter().flatten();
        steps.map(|step| step.words.to_string()).collect()
    }
}

impl Script for ActionImporter {
    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let step = Self::step(scene, step)?;
        Some(Cue {
            code: step.code,
            line: step.line,
            moving: MOVING,
            reading: step.time.saturating_sub(EASE),
        })
    }
}

#[cfg(test)]
mod tests;
