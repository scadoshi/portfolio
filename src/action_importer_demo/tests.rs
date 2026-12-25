//! The code on show holds to the app's file, the imports to a run of the app at 40bf187 against a
//! stand-in server on this machine, with made-up settings, and the steps to the approved design.

use std::fmt::Write as _;

use super::*;
use crate::components::code_block;

const PROCESSOR: &str = include_str!("../../tests/action_importer/processor.rs.txt");
const RUNS: &str = include_str!("../../tests/action_importer/runs.txt");

/// The check and the cross, which the site never shows as text.
const MARKS: [char; 4] = ['\u{2713}', '\u{2714}', '\u{2717}', '\u{2718}'];

fn playback(scene: usize) -> Playback {
    Playback::new(&SCENES[scene]).unwrap()
}

/// The ids of the tiles in `state` at the end of a scene.
fn ends_with(scene: usize, state: &State) -> Vec<String> {
    let tiles = STEPS[scene].last().unwrap().stage.tiles.iter();
    let tiles = tiles.filter(|tile| tile.state == *state);
    tiles
        .map(|tile| tile.action.action_id().to_string())
        .collect()
}

/// Whether `quoted` is `source` with the same indent taken off every line.
fn quotes(source: &[&str], quoted: &[&str]) -> bool {
    let Some(indent) = source[0].strip_suffix(quoted[0]) else {
        return false;
    };
    indent.trim().is_empty()
        && source.iter().zip(quoted).all(|(source, quoted)| {
            source.is_empty() && quoted.is_empty() || source.strip_prefix(indent) == Some(*quoted)
        })
}

#[test]
fn every_line_on_show_is_in_the_app_in_this_order() {
    let source: Vec<&str> = PROCESSOR.lines().collect();
    for excerpt in [&POST, &RETRY, &SETTLE] {
        let quoted: Vec<&str> = excerpt.code.lines().collect();
        let mut from = 0;
        for run in quoted.split(|line| line.trim_start() == "// ...") {
            let found = source[from..]
                .windows(run.len())
                .position(|lines| quotes(lines, run));
            let Some(found) = found else {
                panic!("not in {} in this order:\n{}", excerpt.file, run.join("\n"));
            };
            from += found + run.len();
        }
        let (name, _) = excerpt.file.split_once(" in ").unwrap();
        let function = source[..from].iter().rfind(|line| line.contains("fn "));
        assert!(function.unwrap().contains(&format!("fn {name}(")), "{name}");
    }
}

#[test]
fn every_excerpt_is_highlighted_line_for_line() {
    for excerpt in [&POST, &RETRY, &SETTLE] {
        let html = code_block::highlighted(excerpt.code).unwrap();
        assert_eq!(html.split('\n').count(), excerpt.code.lines().count());
    }
}

#[test]
fn no_mark_is_on_show() {
    let code = [&POST, &RETRY, &SETTLE].map(|excerpt| excerpt.code.to_string());
    for text in code.into_iter().chain(ActionImporter::words()) {
        assert!(!text.contains(MARKS), "{text}");
    }
}

/// An import the way the run of the app was written down.
fn written(name: &str, known: &[ActionId], import: &Import) -> String {
    let list = |ids: &[ActionId]| {
        let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
        ids.join(" ")
    };
    let stats = &import.stats;
    let mut text = format!("{name}\n");
    for post in &import.posts {
        writeln!(text, "post {}", list(&post.ids)).unwrap();
    }
    writeln!(
        text,
        "processed {} imported {} skipped {}",
        stats.processed, stats.imported, stats.skipped
    )
    .unwrap();
    for failed in &stats.failed {
        let id = failed.action.action_id();
        writeln!(text, "failed {id} {}", failed.error_type).unwrap();
    }
    let cache = [known, &import.recorded.concat()].concat();
    writeln!(text, "cache {}", list(&cache)).unwrap();
    text
}

#[test]
fn each_scenes_import_comes_out_as_the_app_has_it() {
    let ours = [0, 1, 2].map(|scene| {
        let name = SCENES[scene].heading.name;
        written(name, &CACHED, &playback(scene).import)
    });
    assert_eq!(ours.join("\n"), RUNS);
}

/// A step of the approved design: each tile's box and slot, each tile's state, Halo's reply, how
/// many groups wait and which line runs.
type Drawn = (&'static str, &'static str, &'static str, usize, usize);

const DESIGN: [&[Drawn]; 3] = [
    &[
        ("f0 f1 f2 f3 f4 f5", "......", "", 0, 0),
        ("f0 f1 f2 f3 f4 f5", ".s..s.", "", 0, 1),
        ("b0 f1 b1 b2 f4 b3", ".s..s.", "", 0, 2),
        ("h0 f1 h1 h2 f4 h3", "osooso", "accepted", 0, 4),
        ("h0 f1 h1 h2 f4 h3", "osooso", "accepted", 0, 7),
    ],
    &[
        ("f0 f1 f2 f3 f4 f5", "......", "", 0, 0),
        ("b0 b1 b2 b3 b4 b5", "......", "", 0, 2),
        ("h0 h1 h2 h3 h4 h5", "......", "404 not found", 0, 4),
        ("b0 b4 b3 b1 b5 b2", "......", "", 3, 4),
        ("h0 b4 b3 h1 b5 h2", "o..o.o", "accepted", 2, 10),
        ("h0 b4 h3 h1 b5 h2", "o..o.o", "404 not found", 1, 8),
        ("h0 b4 r0 h1 b5 h2", "o.xo.o", "404 not found", 1, 13),
        ("h0 h3 r0 h1 h4 h2", "ooxooo", "accepted", 0, 10),
        ("h0 h3 r0 h1 h4 h2", "ooxooo", "", 0, 20),
    ],
    &[
        ("f0 f1 f2 f3 f4 f5", "......", "", 0, 0),
        ("b0 b1 b2 f3 f4 f5", "......", "", 0, 2),
        ("h0 h1 h2 f3 f4 f5", "......", "504 timeout", 0, 4),
        ("h0 h1 h2 f3 f4 f5", "......", "504 timeout", 0, 2),
        ("r0 r1 r2 f3 f4 f5", "xxx...", "", 0, 12),
        ("r0 r1 r2 b0 b1 b2", "xxx...", "", 0, 2),
        ("r0 r1 r2 h3 h4 h5", "xxxooo", "accepted", 0, 5),
        ("r0 r1 r2 h3 h4 h5", "xxxooo", "", 0, 14),
    ],
];

#[test]
fn every_step_is_the_designs() {
    assert_eq!(STEPS.len(), DESIGN.len());
    for (steps, design) in STEPS.iter().zip(DESIGN) {
        assert_eq!(steps.len(), design.len());
        for (step, (places, states, reply, groups, line)) in steps.iter().zip(design) {
            let stage = &step.stage;
            let place = |tile: &Tile| {
                let zone = match tile.zone {
                    Zone::File => 'f',
                    Zone::Batch => 'b',
                    Zone::Halo => 'h',
                    Zone::Retry => 'r',
                };
                format!("{zone}{}", tile.slot)
            };
            let mark = |tile: &Tile| match tile.state {
                State::Waiting => '.',
                State::Skipped => 's',
                State::Imported => 'o',
                State::Failed(_) => 'x',
            };
            let placed: Vec<String> = stage.tiles.iter().map(place).collect();
            assert_eq!(placed.join(" "), *places, "{}", step.words);
            let marks: String = stage.tiles.iter().map(mark).collect();
            assert_eq!(marks, *states, "{}", step.words);
            assert_eq!(stage.reply_words(), *reply, "{}", step.words);
            assert_eq!(stage.groups.len(), *groups, "{}", step.words);
            assert_eq!(step.line, Some(*line), "{}", step.words);
        }
    }
}

#[test]
fn a_batch_skips_the_cached_ids_and_sends_the_rest_in_one_post() {
    let steps = &STEPS[0];
    assert_eq!(steps[1].stage.matched, CACHED);
    assert_eq!(steps[2].stage.matched, []);
    assert_eq!(ends_with(0, &State::Skipped), ["9002", "9005"]);
    assert_eq!(
        ends_with(0, &State::Imported),
        ["9001", "9003", "9004", "9006"]
    );
    let import = playback(0).import;
    assert_eq!(import.posts.len(), 1);
    assert_eq!(import.stats.failed.len(), 0);
    assert_eq!(steps[3].stage.cache, CACHED);
    let cache = [9002, 9005, 9001, 9003, 9004, 9006].map(ActionId::new);
    assert_eq!(steps[4].stage.cache, cache);
}

#[test]
fn a_missing_ticket_fails_alone_after_a_post_for_each_ticket() {
    let missing = State::Failed("Ticket not found".to_string());
    assert_eq!(ends_with(1, &missing), ["9013"]);
    let imported = ["9011", "9012", "9014", "9015", "9016"];
    assert_eq!(ends_with(1, &State::Imported), imported);
    let import = playback(1).import;
    let replies: Vec<Reply> = import.posts.iter().map(|post| post.reply).collect();
    let (ok, missing) = (Reply::Accepted, Reply::NotFound);
    assert_eq!(replies, [missing, ok, missing, ok]);
    let groups = [(4102, 0, 2), (4107, 3, 3), (4115, 4, 5)];
    let groups = groups.map(|(ticket, first, last)| Group {
        ticket,
        first,
        last,
    });
    assert_eq!(STEPS[1][3].stage.groups, groups);
    let said = STEPS[1].last().unwrap().words;
    let stats = import.stats;
    let recovered = format!("Recovered {} of {}.", stats.imported, stats.processed);
    assert_eq!(said, recovered);
}

#[test]
fn a_timeout_fails_its_batch_without_a_second_post() {
    let timeout = State::Failed("Gateway timeout".to_string());
    assert_eq!(ends_with(2, &timeout), ["9021", "9022", "9023"]);
    assert_eq!(ends_with(2, &State::Imported), ["9024", "9025", "9026"]);
    let posts = playback(2).import.posts;
    let replies: Vec<Reply> = posts.iter().map(|post| post.reply).collect();
    assert_eq!(replies, [Reply::Timeout, Reply::Accepted]);
    let doubted = STEPS[2].iter().map(|step| step.stage.doubted.len());
    assert_eq!(doubted.collect::<Vec<_>>(), [0, 0, 0, 3, 3, 3, 3, 3]);
}

#[test]
fn every_act_of_an_import_is_played() {
    for (scene, steps) in SCENES.iter().zip(STEPS.iter()) {
        let mut playback = Playback::new(scene).unwrap();
        for act in scene.beats.iter().flat_map(|beat| beat.acts) {
            playback.act(*act);
        }
        assert_eq!(playback.sent, playback.import.posts.len());
        assert_eq!(playback.recorded, playback.import.recorded.len());
        assert!(steps.iter().all(|step| step.time > MOVING));
    }
}

#[test]
fn a_scene_has_the_list_it_fills() {
    let shelves = STEPS.iter().map(|steps| steps[0].stage.shelf.name());
    let names = ["Cache of imported ids", "retry.csv", "retry.csv"];
    assert_eq!(shelves.collect::<Vec<_>>(), names);
}
