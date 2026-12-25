//! The rule holds to Zwipe's files, the flight to numbers from its script, and the scenes to both.

use super::*;
use crate::components::demo_player::Place;
use crate::zwipe::dynamic_swipe::direction;

const CARD_MOTION: &str = include_str!("../../tests/zwipe/card_motion.rs.txt");
const DYNAMIC_SWIPE: &str = include_str!("../../tests/zwipe/dynamic_swipe.rs.txt");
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

/// Each copy with its git blob id in Zwipe's repository at 6100bdcee.
const SOURCES: [(&str, &str); 2] = [
    (
        "card_motion.rs.txt",
        "00635b813c37b82912c2c58c74d2a50ba4998dba",
    ),
    (
        "dynamic_swipe.rs.txt",
        "e07fbebb16ca913539d05eb316fd5021b405adfe",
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

/// The code without what only says who may see it and where a module is.
fn bare(code: &str) -> String {
    code.replace("pub(crate) ", "")
        .replace("super::", "crate::")
}

#[test]
fn the_rule_is_zwipes_own_rust() {
    for (ours, theirs, least) in [
        (include_str!("../zwipe/card_motion.rs"), CARD_MOTION, 9),
        (include_str!("../zwipe/dynamic_swipe.rs"), DYNAMIC_SWIPE, 9),
    ] {
        let theirs = bare(theirs);
        let mut held = 0;
        // Only some of the `impl` is here, so its first line is held apart.
        let ours = bare(ours).replace("impl Release {\n", "impl Release {\n\n");
        for piece in ours.split("\n\n") {
            if piece.starts_with("//!") || piece.starts_with("use ") {
                continue;
            }
            assert!(theirs.contains(piece.trim_end()), "not in Zwipe: {piece}");
            held += 1;
        }
        assert!(held >= least, "only {held} pieces held");
    }
}

#[test]
fn every_line_on_show_is_in_the_file_in_order() {
    let files = [CARD_MOTION, DYNAMIC_SWIPE].map(bare);
    let shown: Vec<&str> = CODE.code.split("\n\n").collect();
    assert_eq!(shown.len(), 3);
    // main.css opens a phone's code on its last nine lines, 23 down.
    assert_eq!(CODE.code.lines().count(), 32);
    for (function, (file, indent)) in
        shown
            .into_iter()
            .zip([(&files[0], ""), (&files[1], "    "), (&files[1], "")])
    {
        let mut lines = file.lines();
        let mut is_next = false;
        for line in function.lines() {
            if line.trim() == "// ..." {
                is_next = false;
                continue;
            }
            let line = format!("{indent}{line}");
            if is_next {
                assert_eq!(lines.next(), Some(line.as_str()), "a line left out unsaid");
            } else {
                assert!(lines.any(|real| real == line), "not in Zwipe: {line}");
            }
            is_next = true;
        }
    }
}

/// A slow drag by `(x, y)` that stands still before it lets go.
fn dragged(x: f64, y: f64) -> Release {
    let mut press = Press::new((400.0, 400.0), 1000.0, Pose::default(), 0.0);
    for i in 1..=20 {
        let share = f64::from(i) / 20.0;
        press.moved(
            (400.0 + x * share, 400.0 + y * share),
            1000.0 + 40.0 * f64::from(i),
        );
    }
    press.release(Ending::LetGo, 1900.0)
}

#[test]
fn each_direction_the_dead_zone_and_the_edges() {
    let at = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        direction(Velocity {
            x: cos * 1000.0,
            y: -sin * 1000.0,
        })
    };
    for (center, way) in [
        (0.0, Swipe::Right),
        (90.0, Swipe::Up),
        (180.0, Swipe::Left),
        (-90.0, Swipe::Down),
    ] {
        for off in [-34.99, 0.0, 34.99] {
            assert_eq!(at(center + off), Some(way), "{center} {off}");
        }
        for off in [-45.0, -35.01, 35.01, 45.0] {
            assert_eq!(at(center + off), None, "{center} {off}");
        }
    }
    assert_eq!(
        dragged(90.0, 0.0).outcome(),
        Outcome::Throw(Swipe::Right, Velocity { x: 1400.0, y: 0.0 })
    );
    assert_eq!(dragged(89.9, 0.0).outcome(), Outcome::Spring);
    assert_eq!(dragged(0.0, 120.0).outcome(), Outcome::Undo);
    assert_eq!(dragged(80.0, -80.0).outcome(), Outcome::Spring);
    assert_eq!(dragged(9.9, 0.0).outcome(), Outcome::Tap);
    assert_eq!(dragged(10.0, 0.0).outcome(), Outcome::Spring);
}

#[test]
fn a_cancelled_press_only_springs_back() {
    let release = Release {
        ending: Ending::Cancelled,
        ..dragged(200.0, 0.0)
    };
    assert_eq!(release.outcome(), Outcome::Spring);
    let mut turn = Turn::default();
    turn.take((1185.0, 500.0), 0.0, Pose::default(), STAGE.room);
    turn.drag((1385.0, 500.0), 60.0);
    turn.cancel(70.0, STAGE);
    let sight = turn.sight(5000.0, STAGE);
    assert_eq!((sight.top, sight.log.len(), sight.line), (1, 0, None));
    assert!(!turn.is_moving(5000.0));
}

fn numbers(kind: &str) -> Vec<Vec<f64>> {
    let rows = MOTION.lines().filter_map(|line| line.strip_prefix(kind));
    rows.map(|row| row.split_whitespace().map(|n| n.parse().unwrap()).collect())
        .collect()
}

#[test]
fn a_thrown_card_flies_as_zwipes_script_throws_it() {
    let rows = numbers("throw ");
    assert_eq!(rows.len(), 72);
    for row in rows {
        let [w, h, left, top, width, height, x, y, vx, vy, ref at @ ..] = row[..] else {
            panic!("a short row");
        };
        let room = Room {
            left,
            top,
            width,
            height,
            window: (w, h),
        };
        let from = Pose { x, y, turn: 3.0 };
        let flight = Flight::new(room, from, Velocity { x: vx, y: vy }, 0.1);
        for (ms, there) in [100.0, 210.0, 420.0].into_iter().zip(at.chunks(2)) {
            let pose = flight.at(ms);
            assert!((pose.x - there[0]).abs() < 1e-6, "{row:?} {pose:?}");
            assert!((pose.y - there[1]).abs() < 1e-6, "{row:?} {pose:?}");
            assert!((pose.turn - 3.0 - (pose.x - x) * 0.1).abs() < 1e-6);
        }
    }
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

#[test]
fn a_speed_reads_as_the_flick_it_is_and_falls_away_when_the_finger_stops() {
    let mut press = Press::new((0.0, 0.0), 0.0, Pose::default(), 0.0);
    for i in 1..=10 {
        press.moved((f64::from(i) * 10.0, 0.0), f64::from(i) * 8.0);
    }
    let flick = card_motion::flick(&press.trail, 80.0).unwrap();
    assert!((flight::speed(&press.trail, 80.0) - flick.x).abs() < 1e-9);
    assert!(flight::speed(&press.trail, 121.0) < f64::EPSILON);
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
        (0, vec![Right], "RIGHT_LOW", "Swiped right. 134px"),
        (
            1,
            vec![Right, Left],
            "LEFT_LOW",
            "Swiped left. A flick, at 10",
        ),
        (
            2,
            vec![Right, Left],
            "_ => None",
            "Sprang back. 44° is between right and up.",
        ),
        (
            3,
            vec![Right, Left, Down],
            "DOWN_LOW",
            "Undo. The last card",
        ),
    ] {
        let end = end_of(scene, 2);
        assert_eq!(end.log, log);
        assert_eq!(end.line, CODE.line(line, 0), "scene {scene}");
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
