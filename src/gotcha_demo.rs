//! The scenes of the Gotcha page's demo: a touch, a burst of keys and the secret, each step beside
//! the line of Gotcha that is behind it, then a turn for the visitor. The two rules, a photo a
//! second and the last four keys, run here as they do in Gotcha.

use std::collections::VecDeque;
use std::time::Duration;

use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;

/// What macOS calls for every key press and mouse event.
static TAP: Excerpt = Excerpt {
    file: "run/macos.rs",
    lang: "rust",
    code: "move |_, kind, event| {
    if matches!(kind, CGEventType::KeyDown) {
        // ...
        if unlocks {
            seen_unlock.store(true, Ordering::Relaxed);
            CFRunLoop::get_current().stop();
            return CallbackResult::Drop;
        }
    }
    // The main thread may have stopped shooting; the grab holds either way.
    shots.send(()).ok();
    CallbackResult::Drop
},",
};

/// The photo, unless one was just taken.
static SHOT: Excerpt = Excerpt {
    file: "gotcha.rs",
    lang: "rust",
    code: "pub(crate) fn on_input(&mut self) -> anyhow::Result<()> {
    if !self.shutter.fire(Instant::now()) {
        return Ok(());
    }
    let image = self.camera.shoot()?;
    let file_name = domain::file_name(&Zoned::now());
    image.save(self.output_dir.join(&file_name))?;
    println!(\"Gotcha! {file_name} saved\");
    Ok(())
}",
};

/// The window the secret is matched in.
static PRESS: Excerpt = Excerpt {
    file: "domain.rs",
    lang: "rust",
    code: "pub(crate) fn press(&mut self, key: K) -> bool {
    if self.secret.is_empty() {
        return false;
    }
    if self.recent.len() == self.secret.len() {
        self.recent.pop_front();
    }
    self.recent.push_back(key);
    let unlocked = self.recent.iter().eq(self.secret.iter());
    if unlocked {
        self.recent.clear();
    }
    unlocked
}",
};

/// The most lines any of the code has.
pub(crate) const LINES: usize = 14;

/// What unlocks the desk: Gotcha's own default.
const SECRET: [char; 4] = ['t', 'e', 's', 't'];

/// The least time between two photos.
pub(crate) const INTERVAL: Duration = Duration::from_secs(1);

/// The time of day the desk's clock starts at, 9:08:38.370.
const START: Duration = Duration::from_millis(32_918_370);

/// Matches key presses against the secret, one press at a time, as Gotcha's `Unlock` does.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Unlock {
    secret: Vec<char>,
    recent: VecDeque<char>,
}

impl Unlock {
    /// Feeds one key press. True when the last presses spell the secret.
    fn press(&mut self, key: char) -> bool {
        if self.secret.is_empty() {
            return false;
        }
        if self.recent.len() == self.secret.len() {
            self.recent.pop_front();
        }
        self.recent.push_back(key);
        let unlocked = self.recent.iter().eq(self.secret.iter());
        if unlocked {
            self.recent.clear();
        }
        unlocked
    }
}

/// Allows one shot per interval, as Gotcha's `Shutter` does. The first request always fires. Its
/// times are since the desk was locked, where Gotcha reads the system's clock.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Shutter {
    interval: Duration,
    last: Option<Duration>,
}

impl Shutter {
    /// True when a shot is allowed at `now`, which then starts the next interval.
    fn fire(&mut self, now: Duration) -> bool {
        if !self.left(now).is_zero() {
            return false;
        }
        self.last = Some(now);
        true
    }

    /// How long after `now` the next shot is allowed.
    fn left(&self, now: Duration) -> Duration {
        self.last.map_or(Duration::ZERO, |last| {
            self.interval.saturating_sub(now.saturating_sub(last))
        })
    }
}

/// Something done to the desk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Touch {
    /// A key press.
    Key(char),
    /// The mouse, moved or pressed.
    Mouse,
}

/// What a touch came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The camera took a photo.
    Shot,
    /// The last photo is less than a second old.
    TooSoon,
    /// The secret was typed.
    Unlocked,
}

/// The locked desk: the two rules, and what they have come to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Desk {
    unlock: Unlock,
    shutter: Shutter,
    is_locked: bool,
    photos: Vec<Duration>,
    keys: usize,
    moves: usize,
}

impl Desk {
    /// A desk nobody has touched.
    pub(crate) fn new() -> Self {
        Self {
            unlock: Unlock {
                secret: SECRET.to_vec(),
                recent: VecDeque::with_capacity(SECRET.len()),
            },
            shutter: Shutter {
                interval: INTERVAL,
                last: None,
            },
            is_locked: true,
            photos: Vec::new(),
            keys: 0,
            moves: 0,
        }
    }

    /// Touches the desk at `now`, the time since it was locked. A key press that unlocks takes no
    /// photo.
    pub(crate) fn touch(&mut self, touch: Touch, now: Duration) -> Outcome {
        match touch {
            Touch::Key(key) => {
                self.keys = self.keys.saturating_add(1);
                if self.unlock.press(key) {
                    self.is_locked = false;
                    return Outcome::Unlocked;
                }
            }
            Touch::Mouse => self.moves = self.moves.saturating_add(1),
        }
        if self.shutter.fire(now) {
            self.photos.push(now);
            Outcome::Shot
        } else {
            Outcome::TooSoon
        }
    }

    /// Whether the keyboard and mouse are held.
    pub(crate) fn is_locked(&self) -> bool {
        self.is_locked
    }

    /// The last four keys, the newest last. Once unlocked they are the secret.
    pub(crate) fn recent(&self) -> [Option<char>; SECRET.len()] {
        let mut slots = [None; SECRET.len()];
        let recent = self.unlock.recent.iter().rev().copied();
        let secret = SECRET.iter().rev().copied();
        let keys: Vec<char> = if self.is_locked {
            recent.collect()
        } else {
            secret.collect()
        };
        for (slot, key) in slots.iter_mut().rev().zip(keys) {
            *slot = Some(key);
        }
        slots
    }

    /// How many keys were pressed.
    pub(crate) fn keys(&self) -> usize {
        self.keys
    }

    /// How many times the mouse was touched.
    pub(crate) fn moves(&self) -> usize {
        self.moves
    }

    /// When each photo was taken, the newest last.
    pub(crate) fn photos(&self) -> &[Duration] {
        &self.photos
    }

    /// The part of a second left at `now` until the next photo, from 1 to 0.
    pub(crate) fn left(&self, now: Duration) -> f64 {
        self.shutter
            .left(now)
            .div_duration_f64(self.shutter.interval)
    }
}

/// The time in the name of a photo taken `at` this long after the desk was locked: the hour and
/// minute, then the second. Gotcha puts the date before it and `.png` after.
pub(crate) fn stamp(at: Duration) -> (String, String) {
    let day = START.saturating_add(at);
    let seconds = day.as_secs();
    let (hours, minutes) = ((seconds / 3600) % 24, (seconds / 60) % 60);
    (
        format!("{hours:02}-{minutes:02}-"),
        format!("{:02}.{:03}", seconds % 60, day.subsec_millis()),
    )
}

/// A line of code by the way it starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct At {
    /// The code it is in.
    pub code: &'static Excerpt,
    line: &'static str,
}

impl At {
    /// The line's index.
    pub(crate) fn line(self) -> Option<usize> {
        self.code.line(self.line, 0)
    }
}

const fn at(code: &'static Excerpt, line: &'static str) -> At {
    At { code, line }
}

const SENT: At = at(&TAP, "shots.send");
const DROPPED: At = at(&TAP, "CallbackResult::Drop");
const STOPPED: At = at(&TAP, "CFRunLoop::get_current()");
const FIRED: At = at(&SHOT, "if !self.shutter");
const REFUSED: At = at(&SHOT, "return Ok(());");
const SHOOTS: At = at(&SHOT, "let image");
const SAVES: At = at(&SHOT, "image.save");
const OLDEST: At = at(&PRESS, "self.recent.pop_front()");
const PUSHED: At = at(&PRESS, "self.recent.push_back");
const MATCHED: At = at(&PRESS, "let unlocked");

/// What is said before the visitor touches anything.
const UNTOUCHED: &str = "Nobody has touched it yet.";
const TOO_SOON: &str = "Too soon. No photo.";

impl Outcome {
    /// What is said of a visitor's touch, and the line behind it.
    pub(crate) fn told(self) -> (&'static str, At) {
        match self {
            Self::Shot => ("Caught.", SHOOTS),
            Self::TooSoon => (TOO_SOON, FIRED),
            Self::Unlocked => ("Unlocked. It locks again in a moment.", MATCHED),
        }
    }
}

/// What is said, and the line on show, before the visitor touches anything.
pub(crate) const OPENING: (&str, At) = (UNTOUCHED, SENT);

/// A step: what is done to the desk, what is said of it and the line behind it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Step {
    /// What is touched.
    pub touch: Option<Touch>,
    /// The time on the desk's clock since the step before, in milliseconds.
    after: u32,
    /// What is said.
    pub words: &'static str,
    /// The line behind it.
    pub at: At,
    /// How long it stays up, in milliseconds.
    shown: u32,
}

impl Step {
    /// How long its motion takes, in milliseconds.
    pub(crate) fn moving(&self) -> u32 {
        self.shown.min(900)
    }
}

/// A scene: what its button and its summary say, and its steps.
#[derive(Debug)]
struct Scene {
    heading: Heading,
    steps: &'static [Step],
}

const fn step(touch: Option<Touch>, after: u32, words: &'static str, at: At, shown: u32) -> Step {
    Step {
        touch,
        after,
        words,
        at,
        shown,
    }
}

const fn key(key: char, after: u32, words: &'static str, at: At, shown: u32) -> Step {
    step(Some(Touch::Key(key)), after, words, at, shown)
}

/// The visitor's scene, the one after the played ones.
pub(crate) const YOURS: usize = 3;

/// The scenes in the order they play.
static SCENES: [Scene; 4] = [
    Scene {
        heading: Heading {
            name: "A touch",
            summary: "Touch anything and nothing happens, except a photo.",
        },
        steps: &[
            step(
                None,
                0,
                "The desk is locked and nobody is there.",
                DROPPED,
                1500,
            ),
            step(
                Some(Touch::Mouse),
                900,
                "Someone moves the mouse. Nothing happens on screen.",
                DROPPED,
                1700,
            ),
            step(None, 0, "But the camera shoots.", SHOOTS, 1700),
            step(
                None,
                0,
                "The photo is named for the time it was taken.",
                SAVES,
                1800,
            ),
        ],
    },
    Scene {
        heading: Heading {
            name: "Mashing keys",
            summary: "Mashing keys still gets one photo a second.",
        },
        steps: &[
            key(
                'f',
                1900,
                "They try a key. Over a second has passed, so it shoots.",
                SHOOTS,
                1100,
            ),
            key('j', 180, TOO_SOON, FIRED, 650),
            key('l', 170, TOO_SOON, FIRED, 650),
            key('d', 190, TOO_SOON, REFUSED, 1100),
            key(
                'k',
                800,
                "A second is up, so this one counts.",
                SHOOTS,
                1700,
            ),
        ],
    },
    Scene {
        heading: Heading {
            name: "The secret",
            summary: "Only the secret lets go. Here it is test.",
        },
        steps: &[
            key(
                't',
                2600,
                "You come back and type the secret.",
                PUSHED,
                1300,
            ),
            key('e', 240, "Only the last four keys count.", OLDEST, 1000),
            key('s', 220, "Only the last four keys count.", PUSHED, 1000),
            key('t', 230, "The last four spell test.", MATCHED, 1500),
            step(
                None,
                0,
                "Unlocked. The keyboard and mouse are yours again.",
                STOPPED,
                2200,
            ),
        ],
    },
    Scene {
        heading: Heading {
            name: "Your turn",
            summary: "Press the keys or the mouse. Type test to unlock it.",
        },
        steps: &[step(None, 0, UNTOUCHED, SENT, EASE)],
    },
];

/// The desk Gotcha locks, played and then handed to the visitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gotcha {}

/// The desk at a played step.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Played {
    /// What the touches so far have come to.
    pub desk: Desk,
    /// Whether this step took a photo.
    pub shot: bool,
    /// The part of a second until the next photo, as the step starts and as the next one does.
    pub left: (f64, f64),
}

impl Gotcha {
    /// A step of a scene, each counted from 0.
    pub(crate) fn step(scene: usize, step: usize) -> Option<&'static Step> {
        SCENES.get(scene)?.steps.get(step)
    }

    /// The desk at a step of a played scene, every touch up to it made.
    pub(crate) fn played(scene: usize, step: usize) -> Played {
        let mut played = Played {
            desk: Desk::new(),
            shot: false,
            left: (0.0, 0.0),
        };
        let mut now = Duration::ZERO;
        let steps = SCENES.iter().take(YOURS).enumerate();
        let steps =
            steps.flat_map(|(i, scene)| (0..).zip(scene.steps).map(move |(j, s)| (i, j, s)));
        for (i, j, next) in steps {
            now = now.saturating_add(Duration::from_millis(next.after.into()));
            if (i, j) > (scene, step) {
                played.left.1 = played.desk.left(now);
                return played;
            }
            let outcome = next.touch.map(|touch| played.desk.touch(touch, now));
            played.shot = outcome == Some(Outcome::Shot);
            let left = played.desk.left(now);
            played.left = (left, left);
        }
        played
    }

    /// Everything that is said, each once.
    pub(crate) fn words() -> Vec<String> {
        let steps = SCENES.iter().flat_map(|scene| scene.steps);
        let outcomes = [Outcome::Shot, Outcome::TooSoon, Outcome::Unlocked];
        let mut words = Vec::new();
        for said in steps
            .map(|step| step.words)
            .chain(outcomes.map(|outcome| outcome.told().0))
        {
            if !words.iter().any(|word| word == said) {
                words.push(said.to_string());
            }
        }
        words
    }
}

impl Script for Gotcha {
    /// The visitor's touches pick the line too.
    const PLACES_CODE: bool = true;

    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let step = Self::step(scene, step)?;
        Some(Cue {
            code: step.at.code,
            line: step.at.line(),
            moving: step.moving(),
            reading: step.shown.saturating_sub(EASE),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use super::*;
    use crate::components::code_block;

    /// Each excerpt with the file it quotes, kept whole in `tests/gotcha`, and that file's git blob
    /// id in Gotcha's repository at 77b7259.
    const SOURCES: [(&Excerpt, &str, &str); 3] = [
        (
            &TAP,
            "macos.rs.txt",
            "1dfb6447ab3c2a08c7799c09a7cee6dfe60aa4e5",
        ),
        (
            &SHOT,
            "gotcha.rs.txt",
            "8d3a63edc44d37700d1e84510b6ebb28b63fffba",
        ),
        (
            &PRESS,
            "domain.rs.txt",
            "c6046b4ccd55e784a935661d2ce5c467b91487bd",
        ),
    ];

    fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    /// Types `keys` a tenth of a second apart and says what the last one came to.
    fn typed(desk: &mut Desk, keys: &str) -> Option<Outcome> {
        let presses = (0..).step_by(100).zip(keys.chars());
        presses
            .map(|(at, key)| desk.touch(Touch::Key(key), ms(at)))
            .last()
    }

    /// Whether `quoted` is `source` with the same indent taken off every line.
    fn quotes(source: &[&str], quoted: &[&str]) -> bool {
        let Some(indent) = source[0].strip_suffix(quoted[0]) else {
            return false;
        };
        indent.trim().is_empty()
            && source.iter().zip(quoted).all(|(source, quoted)| {
                source.is_empty() && quoted.is_empty()
                    || source.strip_prefix(indent) == Some(*quoted)
            })
    }

    #[test]
    fn every_line_on_show_is_in_the_source_it_quotes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gotcha");
        for (excerpt, file, _) in SOURCES {
            let source = std::fs::read_to_string(dir.join(file)).unwrap();
            let source: Vec<&str> = source.lines().collect();
            let quoted: Vec<&str> = excerpt.code.lines().collect();
            let mut from = 0;
            for run in quoted.split(|line| line.trim_start().starts_with("// ...")) {
                let found = source[from..]
                    .windows(run.len())
                    .position(|lines| quotes(lines, run));
                let Some(found) = found else {
                    panic!("not in {file} in this order:\n{}", run.join("\n"));
                };
                from += found + run.len();
            }
        }
    }

    #[test]
    fn the_sources_are_the_files_gotcha_s_history_holds() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gotcha");
        for (_, file, blob) in SOURCES {
            let output = Command::new("git")
                .args(["hash-object", "--no-filters"])
                .arg(dir.join(file))
                .output()
                .unwrap();
            let id = String::from_utf8(output.stdout).unwrap();
            assert_eq!(id.trim(), blob, "{file}");
        }
    }

    #[test]
    fn every_line_named_is_in_its_code() {
        let steps = SCENES.iter().flat_map(|scene| scene.steps);
        let told = [Outcome::Shot, Outcome::TooSoon, Outcome::Unlocked].map(|told| told.told().1);
        for at in steps.map(|step| step.at).chain(told).chain([OPENING.1]) {
            assert!(at.line().is_some(), "{}", at.line);
        }
    }

    #[test]
    fn every_excerpt_is_highlighted_line_for_line_and_fits() {
        let counts = SOURCES.map(|(excerpt, ..)| excerpt.code.lines().count());
        assert_eq!(counts.into_iter().max(), Some(LINES));
        for (excerpt, ..) in SOURCES {
            let html = code_block::highlighted(excerpt.code).unwrap();
            assert_eq!(html.split('\n').count(), excerpt.code.lines().count());
        }
    }

    #[test]
    fn the_secret_unlocks_only_typed_in_order() {
        assert_eq!(typed(&mut Desk::new(), "tset"), Some(Outcome::TooSoon));
        assert_eq!(typed(&mut Desk::new(), "tesst"), Some(Outcome::TooSoon));
        assert_eq!(typed(&mut Desk::new(), "test"), Some(Outcome::Unlocked));
    }

    #[test]
    fn a_wrong_key_does_not_lose_a_start_inside_it() {
        assert_eq!(typed(&mut Desk::new(), "testest"), Some(Outcome::TooSoon));
        assert_eq!(typed(&mut Desk::new(), "tetest"), Some(Outcome::Unlocked));
        assert_eq!(typed(&mut Desk::new(), "xxtest"), Some(Outcome::Unlocked));
    }

    #[test]
    fn the_mouse_does_not_break_the_secret() {
        let mut desk = Desk::new();
        typed(&mut desk, "tes");
        desk.touch(Touch::Mouse, ms(400));
        assert_eq!(desk.touch(Touch::Key('t'), ms(500)), Outcome::Unlocked);
        assert!(!desk.is_locked());
    }

    #[test]
    fn a_photo_is_allowed_a_full_second_after_the_last_one() {
        let mut desk = Desk::new();
        assert_eq!(desk.touch(Touch::Mouse, ms(500)), Outcome::Shot);
        assert_eq!(desk.touch(Touch::Mouse, ms(1499)), Outcome::TooSoon);
        assert_eq!(desk.touch(Touch::Mouse, ms(1500)), Outcome::Shot);
        assert_eq!(desk.touch(Touch::Mouse, ms(2400)), Outcome::TooSoon);
        assert_eq!(desk.photos(), [ms(500), ms(1500)]);
    }

    #[test]
    fn the_last_four_keys_are_shown_newest_last() {
        let mut desk = Desk::new();
        assert_eq!(desk.recent(), [None; 4]);
        typed(&mut desk, "ab");
        assert_eq!(desk.recent(), [None, None, Some('a'), Some('b')]);
        typed(&mut desk, "test");
        assert_eq!(desk.recent(), SECRET.map(Some));
    }

    #[test]
    fn a_photo_s_time_carries_into_the_minute_and_the_hour() {
        let name = |at| {
            let (minute, second) = stamp(at);
            minute + &second
        };
        assert_eq!(name(ms(900)), "09-08-39.270");
        assert_eq!(name(ms(21_630)), "09-09-00.000");
        assert_eq!(name(ms(3_600_000)), "10-08-38.370");
    }

    #[test]
    fn the_played_scenes_take_four_photos_and_unlock() {
        let at_end = |scene: usize| {
            let last = SCENES[scene].steps.len() - 1;
            Gotcha::played(scene, last)
        };
        let photos = [at_end(0), at_end(1), at_end(2)].map(|end| end.desk.photos().len());
        assert_eq!(photos, [1, 3, 4]);
        assert!(at_end(1).desk.is_locked());
        assert!(!at_end(2).desk.is_locked());
    }

    #[test]
    fn what_is_said_of_a_played_key_is_what_the_rules_do() {
        for (scene, script) in SCENES.iter().take(YOURS).enumerate() {
            for (i, step) in script.steps.iter().enumerate() {
                let played = Gotcha::played(scene, i);
                if step.words == TOO_SOON {
                    assert!(!played.shot, "scene {scene} step {i}");
                }
                if step.touch.is_some() && step.at == SHOOTS {
                    assert!(played.shot, "scene {scene} step {i}");
                }
            }
        }
    }
}
