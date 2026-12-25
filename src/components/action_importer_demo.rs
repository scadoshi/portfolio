//! The Halo Action Importer page's demo: rows of a file that slide through a batch into Halo, its
//! reply, and the cache or the retry file they end up in.

use dioxus::prelude::*;
use orangui::icons::{ARROW_DOWN, CHECK, DockIcon};

use crate::action_importer::action_object::ActionId;
use crate::action_importer_demo::{
    ActionImporter, Group, ROWS, Shelf, Stage as Held, State, Step, Tile, Zone,
};
use crate::components::demo_motion::Motion;
use crate::components::demo_player::{Place, Player};
use crate::components::layers::{Fading, Laid, use_layers};

/// How many slots stand side by side in a box.
const COLUMNS: usize = 3;
/// How long after one tile leaves the next one does, in milliseconds.
const STAGGER: usize = 45;
/// A cross, drawn as the kit's icons are. The kit has none.
const CROSS: &str = "M6 6l12 12M18 6L6 18";

/// A box's place on the board, counted from 0 at the top.
fn depth(zone: Zone) -> usize {
    match zone {
        Zone::File => 0,
        Zone::Batch => 1,
        Zone::Halo => 2,
        Zone::Retry => 3,
    }
}

/// A slot's column and row, as main.css takes them.
fn spot(slot: usize) -> String {
    format!("--col: {}; --row: {}", slot % COLUMNS, slot / COLUMNS)
}

/// How long each of a step's tiles waits before it leaves, in milliseconds. On the way down the
/// last one leaves first, so none slides over another.
fn waits(before: Option<&Held>, now: &Held) -> Vec<usize> {
    let from = before.map_or(now.tiles.as_slice(), |before| before.tiles.as_slice());
    let pairs = || from.iter().zip(&now.tiles);
    let has_left = |(old, new): (&Tile, &Tile)| old.zone != new.zone || old.slot != new.slot;
    let is_down = pairs().any(|(old, new)| depth(new.zone) > depth(old.zone));
    let moved: Vec<bool> = pairs().map(has_left).collect();
    let count = |tiles: &[bool]| tiles.iter().filter(|moved| **moved).count();
    let turn = |i: usize| {
        let (earlier, later) = moved.split_at_checked(i)?;
        let (own, later) = later.split_first()?;
        let ahead = if is_down { later } else { earlier };
        own.then(|| count(ahead).saturating_mul(STAGGER))
    };
    (0..moved.len())
        .map(|i| turn(i).unwrap_or_default())
        .collect()
}

/// A scene's steps.
fn steps(scene: usize) -> impl Iterator<Item = &'static Step> {
    (0..).map_while(move |step| ActionImporter::step(scene, step))
}

/// Every group a scene posts alone, each once.
fn groups(scene: usize) -> Vec<Group> {
    let mut all = Vec::new();
    for group in steps(scene).flat_map(|step| &step.stage.groups) {
        if !all.contains(group) {
            all.push(*group);
        }
    }
    all
}

/// The ids a scene's cache ends up with, each with the slot in Halo that its tile took. The ones
/// it started with have none.
fn cached(scene: usize) -> Vec<(ActionId, Option<usize>)> {
    let Some(last) = steps(scene).last() else {
        return Vec::new();
    };
    let taken = |id: ActionId| {
        let mut tiles = last.stage.tiles.iter();
        let tile = tiles.find(|tile| tile.zone == Zone::Halo && tile.action.action_id() == id);
        tile.map(|tile| tile.slot)
    };
    let ids = last.stage.cache.iter();
    ids.map(|id| (*id, taken(*id))).collect()
}

/// A box's empty slots. The ones in `doubted` hold a question mark.
#[component]
fn Slots(count: usize, doubted: Vec<usize>) -> Element {
    rsx! {
        div { class: "importer-zone",
            for slot in 0..count {
                span { key: "{slot}", class: "importer-slot",
                    if slot < COLUMNS {
                        b {
                            class: if doubted.contains(&slot) { "importer-on" },
                            aria_hidden: (!doubted.contains(&slot)).then_some("true"),
                            "?"
                        }
                    }
                }
            }
        }
    }
}

/// An action: its id, its ticket, and what has become of it.
#[component]
fn Action(id: ActionId, ticket: u32, style: String, state: State) -> Element {
    let about = if state == State::Skipped {
        "skipped".to_string()
    } else {
        format!("ticket {ticket}")
    };
    rsx! {
        div {
            class: match state {
                State::Waiting => "importer-tile",
                State::Skipped => "importer-tile importer-skipped",
                State::Imported => "importer-tile importer-in",
                State::Failed(_) => "importer-tile importer-failed",
            },
            style,
            span { class: "importer-id",
                "{id}"
                span { class: "importer-marks",
                    DockIcon { path: CHECK }
                    DockIcon { path: CROSS }
                }
            }
            Fading { text: about }
        }
    }
}

/// The tiles where a step puts them, over the boxes. They slide within a scene, and another
/// scene's fade in.
#[component]
fn Tiles(scene: usize, step: usize) -> Element {
    let same_scene = |old: &(usize, usize), new: &(usize, usize)| old.0 == new.0;
    rsx! {
        div { class: "importer-tiles layers",
            for layer in use_layers((scene, step), same_scene) {
                div {
                    key: "{layer.id}",
                    class: layer.class(),
                    aria_hidden: layer.hidden(),
                    {tiles(layer.value)}
                }
            }
        }
    }
}

/// What [`Tiles`] draws for a scene and a step in it.
fn tiles((scene, step): (usize, usize)) -> Element {
    let Some(now) = ActionImporter::step(scene, step) else {
        return rsx! {};
    };
    let stage = &now.stage;
    let before = step.checked_sub(1);
    let before = before.and_then(|step| ActionImporter::step(scene, step));
    let waits = waits(before.map(|step| &step.stage), stage);
    rsx! {
        for group in groups(scene) {
            div {
                key: "{group.ticket}",
                class: "importer-group",
                class: if stage.groups.contains(&group) { "importer-on" },
                style: "{spot(group.first)}; --span: {group.last.saturating_sub(group.first)}",
            }
        }
        for (tile, wait) in stage.tiles.iter().zip(waits) {
            Action {
                key: "{tile.action.action_id()}",
                id: tile.action.action_id(),
                ticket: tile.action.ticket_id,
                style: "--zone: {depth(tile.zone)}; {spot(tile.slot)}; --wait: {wait}ms",
                state: tile.state.clone(),
            }
        }
    }
}

/// The cache, where each new id comes down from its tile in Halo.
fn cache(scene: usize, stage: &Held) -> Element {
    rsx! {
        div { class: "importer-zone importer-cache",
            for (i, (id, taken)) in cached(scene).into_iter().enumerate() {
                {
                    let is_in = stage.cache.contains(&id);
                    let taken = taken.unwrap_or(i);
                    rsx! {
                        span {
                            key: "{id}",
                            class: if is_in { "importer-on" },
                            class: if stage.matched.contains(&id) { "importer-matched" },
                            aria_hidden: (!is_in).then_some("true"),
                            style: "{spot(i)}; --from-col: {taken % COLUMNS}; --from-row: {taken / COLUMNS}",
                            "{id}"
                        }
                    }
                }
            }
        }
    }
}

/// The list beside Halo: the cache, or retry.csv's slots.
#[component]
fn Shelved(scene: usize, step: usize) -> Element {
    let same_shelf = |old: &(usize, usize), new: &(usize, usize)| {
        let shelf = |at: &(usize, usize)| ActionImporter::step(at.0, at.1).map(|at| at.stage.shelf);
        shelf(old) == shelf(new)
    };
    rsx! {
        div { class: "layers",
            for layer in use_layers((scene, step), same_shelf) {
                div {
                    key: "{layer.id}",
                    class: layer.class(),
                    aria_hidden: layer.hidden(),
                    if let Some(step) = ActionImporter::step(layer.value.0, layer.value.1) {
                        match step.stage.shelf {
                            Shelf::Cache => cache(layer.value.0, &step.stage),
                            Shelf::Retry => rsx! { Slots { count: COLUMNS, doubted: Vec::new() } },
                        }
                    }
                }
            }
        }
    }
}

/// What the step says, and the board: the file, the batch, Halo and the list beside it.
#[component]
fn Stage(place: Place<ActionImporter>) -> Element {
    let motion = use_context::<Motion>();
    let Place { scene, step, .. } = place;
    let Some(now) = ActionImporter::step(scene, step) else {
        return rsx! {};
    };
    let stage = &now.stage;
    rsx! {
        div {
            class: "demo-state importer",
            // A step back waits for nothing.
            class: if (motion.rewound)() { "importer-back" },
            p { class: "demo-says demo-laid",
                Laid { texts: ActionImporter::words(), now: now.words }
            }
            div { class: "importer-board",
                p { class: "importer-label", "actions.csv" }
                Slots { count: ROWS, doubted: Vec::new() }
                p { class: "importer-label",
                    DockIcon { path: ARROW_DOWN }
                    "Batch"
                }
                Slots { count: ROWS, doubted: Vec::new() }
                p { class: "importer-label",
                    DockIcon { path: ARROW_DOWN }
                    "Halo"
                    span { class: "importer-reply",
                        Fading { text: stage.reply_words() }
                    }
                }
                Slots { count: ROWS, doubted: stage.doubted.clone() }
                p { class: "importer-label",
                    Fading { text: stage.shelf.name() }
                }
                Shelved { scene, step }
                Tiles { scene, step }
            }
        }
    }
}

/// How a file's rows get into Halo: in batches, around a missing ticket, and after a timeout.
#[component]
pub(crate) fn ActionImporterDemo() -> Element {
    let state = use_callback(move |(place, _): (Place<ActionImporter>, u32)| {
        rsx! {
            Stage { place }
        }
    });
    rsx! {
        Player::<ActionImporter> { title: "From a file to Halo", state }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::demo_player;

    fn waits_at(scene: usize, step: usize) -> Vec<usize> {
        let stage = |step| &ActionImporter::step(scene, step).unwrap().stage;
        waits(step.checked_sub(1).map(stage), stage(step))
    }

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<ActionImporter>();
    }

    #[test]
    fn the_last_tile_leaves_first_on_the_way_down() {
        assert_eq!(waits_at(0, 2), [135, 0, 90, 45, 0, 0]);
        assert_eq!(waits_at(1, 1), [225, 180, 135, 90, 45, 0]);
    }

    #[test]
    fn the_first_tile_leaves_first_on_the_way_up() {
        assert_eq!(waits_at(1, 3), [0, 45, 90, 135, 180, 225]);
    }

    #[test]
    fn a_scene_opens_with_no_waits() {
        assert_eq!(waits_at(2, 0), [0; ROWS]);
    }

    #[test]
    fn a_groups_tiles_share_a_row_and_its_ticket() {
        let all = groups(1);
        assert_eq!(all.len(), 3);
        for group in all {
            assert_eq!(group.first / COLUMNS, group.last / COLUMNS, "{group:?}");
        }
    }

    #[test]
    fn new_ids_come_from_their_tiles_in_halo() {
        let taken: Vec<_> = cached(0).into_iter().map(|(_, slot)| slot).collect();
        assert_eq!(taken, [None, None, Some(0), Some(1), Some(2), Some(3)]);
    }

    #[test]
    fn question_marks_fit_the_first_row() {
        for step in (0..3).flat_map(steps) {
            let stage = &step.stage;
            assert!(stage.doubted.iter().all(|slot| *slot < COLUMNS));
        }
    }
}
