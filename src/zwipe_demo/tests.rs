//! The JavaScript holds to Zwipe's files, and the scenes run on it.

use super::*;
use crate::components::demo_player::Place;

const CARD_MOTION: &str = include_str!("../../tests/zwipe/card_motion.rs.txt");
const DYNAMIC_SWIPE: &str = include_str!("../../tests/zwipe/dynamic_swipe.rs.txt");
/// The page's script.
const SCRIPT: &str = include_str!("../../assets/zwipe_swipe.js");
const MOTION: &str = include_str!("../../tests/zwipe/motion.txt");

const STAGE: Stage = Stage {
    room: Room {
        left: 1090.0,
        top: 270.0,
        width: 190.0,
        height: 265.0,
        window: (1440.0, 900.0),
    },
    is_still: false,
};

/// Each copy with its git blob id in Zwipe's repository at 330c820f.
const SOURCES: [(&str, &str); 2] = [
    (
        "card_motion.rs.txt",
        "943ec6850edf509862bf8ae2904a933d5661e867",
    ),
    (
        "dynamic_swipe.rs.txt",
        "db2d5b0d01fe928524cc4c780a50310be9b134bb",
    ),
];

#[test]
fn the_copies_are_zwipes_files_whole() {
    for (name, blob) in SOURCES {
        let hash = std::process::Command::new("git")
            .args(["hash-object", &format!("tests/zwipe/{name}")])
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&hash.stdout).trim(), blob, "{name}");
    }
}

/// The app's two scripts, with the numbers its Rust puts in.
fn theirs() -> String {
    [CARD_MOTION, DYNAMIC_SWIPE]
        .concat()
        .replace("__COMMIT__", "90")
        .replace("__SECTOR__", "35")
}

/// The app's part of the page's script.
fn ours() -> &'static str {
    let (_, code) = SCRIPT.split_once("  // Zwipe's own code.\n\n").unwrap();
    code.split_once("\n\n  // This page's side again.")
        .unwrap()
        .0
}

/// Whether a line is one of the page's own, which hand out what the line before worked out.
fn is_added(line: &str) -> bool {
    line.trim_start().starts_with("ran(")
}

#[test]
fn the_script_is_zwipes_own_word_for_word() {
    let theirs = theirs();
    let pieces: Vec<&str> = ours().split("\n\n").collect();
    for piece in &pieces {
        let bare: Vec<&str> = piece.lines().filter(|line| !is_added(line)).collect();
        let bare = format!("{}\n", bare.join("\n"));
        assert!(theirs.contains(&bare), "not in Zwipe: {bare}");
    }
    for start in [
        "const FLICK = 800",
        "M.note = ",
        "M.flickOf = ",
        "M.throwPath = ",
        "const TURN_PER_WIDTH = ",
        "const DIRS = ",
        "const sector = ",
        "const lean = ",
        "addEventListener('pointerdown', ",
        "addEventListener('pointermove', ",
        "const release = ",
        "const path = ",
    ] {
        let is_here = |piece: &&&str| piece.lines().any(|line| line.trim().starts_with(start));
        assert_eq!(pieces.iter().filter(is_here).count(), 1, "{start}");
    }
}

/// A line added to the app's code only reads what it hands out.
#[test]
fn the_added_lines_change_nothing() {
    let added: Vec<&str> = ours().lines().filter(|line| is_added(line)).collect();
    assert_eq!(added.len(), 14);
    for line in added {
        let line = line.trim();
        assert!(line.starts_with("ran('") && line.ends_with(");"), "{line}");
        assert!(!line.contains('=') && !line.contains("++"), "{line}");
    }
}

#[test]
fn every_line_on_show_runs_on_the_page_in_order() {
    let running: Vec<&str> = ours()
        .lines()
        .filter(|line| !is_added(line))
        .map(|line| line.strip_prefix("  ").unwrap_or(line))
        .collect();
    let shown: Vec<&str> = CODE.code.split("\n\n").collect();
    assert_eq!(shown.len(), 3);
    for function in shown {
        let mut lines = running.iter().copied();
        let mut is_next = false;
        for line in function.lines() {
            if line.trim() == "// ..." {
                is_next = false;
            } else if is_next {
                assert_eq!(lines.next(), Some(line), "a line left out unsaid");
            } else {
                // A line after a gap may have lost the block it is in.
                let is_it = |real: &str| real.trim() == line.trim();
                assert!(lines.any(is_it), "not on the page: {line}");
                is_next = true;
            }
        }
    }
}

/// What the app says to a card dragged by `x` and `y` in half a second, then held and let go.
fn dragged(x: f64, y: f64) -> Answer {
    let from = (1185.0, 500.0);
    let hand = Hand::take(from, 0.0, STAGE.room).unwrap();
    let to = (from.0 + x, from.1 + y);
    hand.drag(to, 500.0);
    let would = hand.would(to, 900.0).unwrap();
    let answer = hand.release(to, 900.0).unwrap();
    assert_eq!(would, answer, "asking first changes the answer");
    answer
}

#[test]
fn the_steps_run_in_the_order_the_app_has_them() {
    use Step::{
        Aim, Angle, Asked, Dist, Flick, Moved, Near, Nearest, Path, Told, Undo, Unread, Way,
    };
    let read = [
        Moved, Dist, Flick, Aim, Asked, Angle, Near, Nearest, Way, Unread, Undo, Path, Told,
    ];
    for (x, y, lines, way) in [
        (3.0, 3.0, &read[..2], None),
        (40.0, 0.0, &[Moved, Dist, Flick, Aim, Way, Unread][..], None),
        (70.0, -70.0, &read[..10], None),
        (0.0, 100.0, &read[..11], Some(Swipe::Down)),
        (100.0, 0.0, &read[..], Some(Swipe::Right)),
        (-100.0, 0.0, &read[..], Some(Swipe::Left)),
        (0.0, -100.0, &read[..], Some(Swipe::Up)),
    ] {
        let answer = dragged(x, y);
        assert_eq!(answer.lines, lines, "{x}, {y}");
        assert_eq!(answer.swipe(), way, "{x}, {y}");
        assert_eq!(answer.is_tap(), x < 10.0 && y > 0.0 && y < 10.0);
        let is_thrown = matches!(way, Some(Swipe::Left | Swipe::Right | Swipe::Up));
        assert_eq!(answer.path().len(), if is_thrown { 25 } else { 0 });
        // Every step has a line of its own on the panel.
        for step in answer.lines {
            assert!(CODE.line(shown(step), 0).is_some(), "{step:?}");
            assert_eq!(CODE.line(shown(step), 1), None, "{step:?}");
        }
    }
}

/// The panel's lines that `ran`, each by how it begins, with what it says.
fn told(ran: &[Ran]) -> Vec<(&str, &str)> {
    let lines: Vec<&str> = CODE.code.lines().collect();
    ran.iter()
        .map(|ran| {
            let line = lines[ran.line].trim_start();
            let mut rest = line.chars();
            let _ = rest.by_ref().take(10).count();
            let start = line.strip_suffix(rest.as_str()).unwrap();
            (start, ran.value.as_deref().unwrap_or_default())
        })
        .collect()
}

#[test]
fn a_release_says_what_each_line_came_to() {
    let start = [("d.x = e.cl", "100, 0"), ("const dist", "100")];
    let slow = [("const f = ", "null"), ("const v = ", "100, 0")];
    let read = [
        ("const dir ", ""),
        ("const a = ", "0°"),
        ("const near", ""),
        ("return nea", "'right'"),
        ("const dir ", "'right'"),
        ("if (!dir |", "false"),
        ("if (dir ==", "false"),
        ("const fram", "25 frames"),
        ("tell(d.roo", "'right'"),
    ];
    let Run::Released(ran) = Run::released(&dragged(100.0, 0.0)) else {
        panic!("nothing ran");
    };
    assert_eq!(told(&ran), [&start[..], &slow, &read].concat());
    for (x, y, last) in [
        (40.0, 0.0, ("if (!dir |", "true")),
        (70.0, -70.0, ("if (!dir |", "true")),
        (0.0, 100.0, ("if (dir ==", "true")),
    ] {
        let Run::Released(ran) = Run::released(&dragged(x, y)) else {
            panic!("nothing ran for {x}, {y}");
        };
        assert_eq!(told(&ran).last(), Some(&last), "{x}, {y}");
    }
    assert_eq!(Run::released(&dragged(3.0, 3.0)), Run::Idle, "a tap");
}

#[test]
fn a_held_card_runs_the_move_handler() {
    let held = |x, y| {
        let Run::Held(ran) = Run::held(&dragged(x, y)) else {
            panic!("no card is held");
        };
        let [place, lean] = told(&ran)[..] else {
            panic!("{ran:?}");
        };
        assert_eq!((place.0, lean.0), ("drag.x = e", "lean(drag,"));
        (place.1.to_string(), lean.1.to_string())
    };
    for (x, y, place, lean) in [
        (0.0, 0.0, "0, 0", "0%"),
        (45.0, -10.0, "45, -10", "right 50%"),
        (-120.0, 10.0, "-120, 10", "left 100%"),
        (0.0, -88.0, "0, -88", "up 95%"),
        (0.0, 45.0, "0, 45", "down 50%"),
    ] {
        assert_eq!(held(x, y), (place.to_string(), lean.to_string()));
    }
}

#[test]
fn a_flick_counts_before_90_pixels() {
    let hand = Hand::take((1185.0, 500.0), 0.0, STAGE.room).unwrap();
    for i in 1..=8 {
        let i = f64::from(i);
        hand.drag((1185.0 - i * 8.0, 500.0), i * 8.0);
    }
    let answer = hand.release((1121.0, 500.0), 64.0).unwrap();
    assert_eq!(answer.values.flick, Some(1000.0));
    assert_eq!(answer.swipe(), Some(Swipe::Left));
    let Some(Pose { x, .. }) = answer.path().last().copied() else {
        panic!("it flies");
    };
    assert!(x < -1185.0 - 95.0, "still on the page at {x}");
}

#[test]
fn a_press_the_app_would_leave_takes_nothing() {
    let room = Room {
        left: 0.0,
        ..STAGE.room
    };
    assert!(Hand::take((20.0, 300.0), 0.0, room).is_none());
}

/// The rows of `motion.txt` that start with `kind`.
fn numbers(kind: &str) -> Vec<Vec<f64>> {
    let rows = MOTION.lines().filter_map(|line| line.strip_prefix(kind));
    rows.map(|row| row.split(' ').map(|n| n.parse().unwrap()).collect())
        .collect()
}

#[test]
fn a_card_springs_home_on_the_curve_the_browser_draws() {
    type Curve = fn(f64) -> f64;
    let curves: [(&str, Curve); 2] = [("spring ", flight::spring), ("ease-out ", flight::ease_out)];
    for (kind, curve) in curves {
        let rows = numbers(kind);
        assert_eq!(rows.len(), 21);
        for row in rows {
            assert!((curve(row[0]) - row[1]).abs() < 1e-4, "{kind} {row:?}");
        }
    }
}

/// What a scene shows at the end of a step.
fn end_of(scene: usize, step: usize) -> Sight {
    sight(
        f64::from(stretch(scene, step).to),
        STAGE,
        &Turn::default(),
        0.0,
    )
}

#[test]
fn the_scenes_end_as_they_say() {
    use Swipe::{Down, Left, Right};
    for (scene, log, line, words) in [
        (
            0,
            vec![Right],
            "tell(d.root, [0, DIRS",
            "Swiped right. 134px",
        ),
        (
            1,
            vec![Right, Left],
            "tell(d.root, [0, DIRS",
            "Swiped left. A flick, at 10",
        ),
        (
            2,
            vec![Right, Left],
            "if (!dir",
            "Sprang back. 44° is between right and up.",
        ),
        (
            3,
            vec![Right, Left, Down],
            "if (dir === 'down')",
            "Undo. The last card",
        ),
    ] {
        let end = end_of(scene, 2);
        assert_eq!(end.log, log);
        let Run::Released(ran) = end.run else {
            panic!("scene {scene} shows {:?}", end.run);
        };
        let last = ran.last().map(|ran| ran.line);
        assert!(last.is_some(), "scene {scene}");
        assert_eq!(last, CODE.line(line, 0), "scene {scene}");
        assert!(end.words.starts_with(words), "{}", end.words);
        assert!(end.cards.iter().all(|card| !card.is_up), "{:?}", end.cards);
        if scene + 1 < YOURS {
            let next = end_of(scene + 1, 0);
            assert_eq!((next.top, next.log), (end.top, end.log));
        }
    }
    assert_eq!(end_of(3, 2).top, end_of(YOURS, 0).top);
}

#[test]
fn every_step_has_its_own_part_of_the_timeline() {
    let steps = std::iter::successors(Some(Place::<Zwipe>::START), |place| place.next());
    let mut at = 0;
    for place in steps {
        let stretch = stretch(place.scene, place.step);
        assert_eq!(stretch.from, at);
        assert!(place.dwell() >= place.moving());
        at = stretch.to;
    }
    assert!(is_yours(f64::from(at)));
    assert!(!is_yours(f64::from(stretch(3, 2).to)));
}

#[test]
fn a_visitor_throws_and_undoes_and_the_cards_go_round() {
    let mut turn = Turn::default();
    let mut now = 0.0;
    for (x, y) in [(120.0, 0.0), (-120.0, 0.0), (0.0, -120.0), (0.0, 120.0)] {
        turn.take((1185.0, 500.0), now, Pose::default(), STAGE.room);
        turn.drag((1185.0 + x, 500.0 + y), now + 400.0);
        turn.let_go((1185.0 + x, 500.0 + y), now + 900.0, STAGE);
        assert!(turn.is_moving(now + 901.0));
        now += 2000.0;
        assert!(!turn.is_moving(now));
    }
    let sight = turn.sight(now, STAGE);
    assert_eq!(
        sight.log,
        [Swipe::Right, Swipe::Left, Swipe::Up, Swipe::Down]
    );
    assert_eq!(sight.top, 3);
}

#[test]
fn a_card_taken_mid_scene_stays_where_it_stands() {
    let time = f64::from(stretch(2, 1).to) - 200.0;
    let before = played(time, STAGE).unwrap().0;
    let pose = before.cards.iter().find(|card| card.number == before.top);
    let pose = pose.unwrap().pose;
    let mut turn = Turn::taken(time, STAGE, 9000.0).unwrap();
    turn.take((1200.0, 300.0), 9000.0, pose, STAGE.room);
    let after = turn.sight(9000.0, STAGE);
    assert!(matches!(after.run, Run::Held(_)), "{:?}", after.run);
    let card = after.cards.iter().find(|card| card.number == after.top);
    let there = card.unwrap().pose;
    assert!((there.x - pose.x).hypot(there.y - pose.y) < 1e-6);
    assert!((there.turn - pose.turn).abs() < 1e-6);
    // Let go as it was pressed, it springs home and nothing counts.
    turn.let_go((1200.0, 300.0), 9050.0, STAGE);
    assert!(turn.is_moving(9100.0));
    assert_eq!(turn.sight(9400.0, STAGE).log, []);
}

#[test]
fn without_motion_a_throw_is_over_at_once() {
    let still = Stage {
        is_still: true,
        ..STAGE
    };
    let mut turn = Turn::default();
    turn.take((1185.0, 500.0), 0.0, Pose::default(), still.room);
    turn.drag((1385.0, 500.0), 500.0);
    turn.let_go((1385.0, 500.0), 900.0, still);
    let sight = turn.sight(900.0, still);
    assert_eq!((sight.top, sight.cards.len()), (2, 3));
    assert!(
        sight
            .cards
            .iter()
            .all(|card| !card.is_up && card.opacity >= 1.0)
    );
}

/// A flick of 78 pixels left in 78 milliseconds, on a page that hears each part of it later than
/// the last.
#[test]
fn a_flick_is_as_fast_as_the_finger_on_a_page_that_hears_it_late() {
    let mut turn = Turn::default();
    let heard = |happened: f64, late: f64| Moment {
        happened,
        heard: happened + late,
    };
    turn.take(
        (1185.0, 500.0),
        heard(0.0, 5.0),
        Pose::default(),
        STAGE.room,
    );
    for (gone, late) in [(26.0, 30.0), (52.0, 45.0), (78.0, 60.0)] {
        let when = heard(gone, late);
        turn.drag((1185.0 - gone, 500.0), when);
        let live = turn.sight(when.heard, STAGE).reading.unwrap();
        assert!((live.speed - 1000.0).abs() < 1e-6, "{}", live.speed);
        // A finger at rest has no speed.
        let rested = turn.sight(when.heard + 41.0, STAGE).reading.unwrap();
        assert!(rested.speed < 1e-6, "{}", rested.speed);
    }
    let when = heard(86.0, 70.0);
    turn.let_go((1107.0, 500.0), when, STAGE);
    let sight = turn.sight(when.heard, STAGE);
    assert_eq!(sight.words, "Swiped left. A flick, at 1000px/s.");
    // The card flies from when the page let it go, so no part of its flight is skipped.
    assert!(turn.is_moving(when.heard + FLY_MS - 1.0));
}

/// Drags the top card by `by` in 100 milliseconds from `now`, and lets it go 100 later.
fn swipe(turn: &mut Turn, by: (f64, f64), now: f64) {
    let sight = turn.sight(now, STAGE);
    let top = sight.cards.iter().find(|card| card.number == sight.top);
    turn.take((1185.0, 400.0), now, top.unwrap().pose, STAGE.room);
    let to = (1185.0 + by.0, 400.0 + by.1);
    turn.drag(to, now + 100.0);
    turn.let_go(to, now + 200.0, STAGE);
}

#[test]
fn an_undone_card_stays_up_until_the_dragged_one_is_home() {
    let mut turn = Turn::default();
    swipe(&mut turn, (0.0, 120.0), 0.0);
    for after in 0..=310 {
        let now = 200.0 + f64::from(after);
        let sight = turn.sight(now, STAGE);
        let is_up = |number| {
            let card = sight.cards.iter().find(|card| card.number == number);
            card.unwrap().is_up
        };
        assert_eq!(sight.top, 0);
        assert_eq!(is_up(1), after < 300, "{after}ms");
        assert_eq!(is_up(0), after < 300, "{after}ms");
    }
}

#[test]
fn a_card_taken_on_its_way_back_goes_on_coming_and_counts() {
    for gap in [0.0, 60.0, 120.0, 200.0, 260.0] {
        let mut turn = Turn::of(Desk::after(&[Swipe::Right, Swipe::Left]));
        swipe(&mut turn, (0.0, 120.0), 0.0);
        let now = 200.0 + gap;
        let before = turn.sight(now, STAGE);
        let pose = |sight: &Sight, number| {
            let card = sight.cards.iter().find(|card| card.number == number);
            card.unwrap().pose
        };
        turn.take((1185.0, 400.0), now, pose(&before, 1), STAGE.room);
        let (was, is) = (pose(&before, 1), pose(&turn.sight(now, STAGE), 1));
        assert!((was.x - is.x).hypot(was.y - is.y) < 1e-6, "{gap}ms");
        turn.drag((1185.0, 520.0), now + 100.0);
        let held = pose(&turn.sight(now + 210.0, STAGE), 1);
        assert!(held.x.abs() < 1e-6, "{gap}ms: {held:?}");
        // The first card is still springing home when the second is let go.
        let spring = pose(&turn.sight(now + 60.0, STAGE), 2);
        turn.let_go((1185.0, 520.0), now + 60.0, STAGE);
        let still = pose(&turn.sight(now + 60.0, STAGE), 2);
        assert!((spring.y - still.y).abs() < 1e-6, "{gap}ms");
        assert_eq!(turn.log, [Swipe::Down, Swipe::Down], "{gap}ms");
        assert_eq!(turn.desk.top(), 0);
    }
}
