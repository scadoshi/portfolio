//! The scenes of the Zwipe page's demo: a throw, a flick, a corner and an undo, played by the same
//! rule that answers the visitor's own drag. The rule is Zwipe's JavaScript, which
//! [`crate::zwipe::hand`] asks.

use crate::components::demo_motion::Stretch;
use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;
use crate::zwipe::flight::{self, FLY_MS, Flight, Pose, Room, SPRING_MS};
use crate::zwipe::hand::{Answer, Hand, Step, Swipe};

/// What runs while a card is held and when it is let go, in the app's own lines.
pub(crate) static CODE: Excerpt = Excerpt {
    file: "The JavaScript in dynamic_swipe.rs",
    lang: "javascript",
    code: "addEventListener('pointermove', (e) => {
  // ...
  drag.x = e.clientX - drag.px; drag.y = e.clientY - drag.py; drag.rot = drag.x * drag.turn;
  M.note(drag, e);
  lean(drag, drag.x, drag.y);
  // ...
}, true);

const release = (e) => {
  // ...
  d.x = e.clientX - d.px; d.y = e.clientY - d.py; d.rot = d.x * d.turn;
  const dist = Math.hypot(d.x, d.y);
  // ...
  const f = up ? M.flickOf(d, e) : null;
  const v = f ? [f.vx, f.vy] : dist >= COMMIT_PX ? [d.x, d.y] : null;
  const dir = v && sector(v[0], v[1]);
  if (!dir || !(d.root.dataset.allowed || '').split(' ').includes(dir)) { spring(d.root); return; }
  if (dir === 'down') { spring(d.root); tell(d.root, [0, 3, 0, 0, 0, 0, 0, 0]); return; }
  // ...
  const frames = path(d.el, d.x, d.y, d.rot, vx, vy, d.turn), start = document.timeline.currentTime;
  // ...
  tell(d.root, [0, DIRS.indexOf(dir), d.x, d.y, d.rot, vx, vy, d.turn]);
};

const sector = (x, y) => {
  const a = (Math.atan2(-y, x) * 180) / Math.PI;
  const near = (c) => Math.abs(((a - c + 540) % 360) - 180) <= SECTOR;
  return near(0) ? 'right' : near(90) ? 'up' : near(180) ? 'left' : near(-90) ? 'down' : null;
};",
};

/// How long the cards behind take to move up or back, in milliseconds.
const PILE_MS: f64 = 200.0;
/// How long a card takes to fade in at the back of the pile, in milliseconds.
const FRESH_MS: f64 = 240.0;
/// How long an undone card takes to come back, in milliseconds.
const RETURN_MS: f64 = 200.0;
/// How long the finger takes to show or go, in milliseconds.
const FINGER_MS: f64 = 160.0;
/// How long a scene stands at rest on the timeline before its finger comes, in milliseconds.
const REST_MS: u32 = 200;
/// The scene where only the visitor drags.
pub(crate) const YOURS: usize = 4;
/// What the page says before the visitor's first drag.
const INVITE: &str = "Drag the card up, down, left or right.";

/// How a card in the pile stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Card {
    /// Counts up through the pile. The faces repeat.
    pub number: usize,
    pub pose: Pose,
    /// How far back it is: 0 on top, 2 at the back.
    pub depth: f64,
    pub opacity: f64,
    /// Whether it is off the pile, over everything on the page.
    pub is_up: bool,
}

/// A card on its way off the screen.
#[derive(Clone, Debug, PartialEq)]
struct Flying {
    number: usize,
    flight: Flight,
    since: f64,
    /// How many times slower than life it flies.
    slow: f64,
}

/// The pile, what was thrown off it and what is still moving. Times are in milliseconds, on the
/// timeline for a played scene and on the page's clock for the visitor.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Desk {
    thrown: Vec<Swipe>,
    flying: Vec<Flying>,
    /// The cards on their way home, from where and since when. A quick second undo makes two.
    springing: Vec<(usize, Pose, f64)>,
    /// The undone card on its way back, the way it had left and since when.
    returning: Option<(usize, Swipe, f64)>,
    /// When the pile last moved up, or back for an undo.
    moved: Option<(Swipe, f64)>,
}

/// How things move: in `room`, `slow` times slower than life, or not at all when `is_still`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stage {
    pub room: Room,
    pub is_still: bool,
}

/// How much of a motion that began at `since` and takes `length` is over.
fn part(now: f64, since: f64, length: f64) -> f64 {
    ((now - since) / length).clamp(0.0, 1.0)
}

impl Desk {
    fn after(thrown: &[Swipe]) -> Self {
        Self {
            thrown: thrown.to_vec(),
            ..Self::default()
        }
    }

    /// The number of the card on top.
    pub(crate) fn top(&self) -> usize {
        self.thrown.len()
    }

    /// The same desk with every motion's start moved by `by`.
    fn shifted(mut self, by: f64) -> Self {
        for flying in &mut self.flying {
            flying.since += by;
        }
        for (.., since) in &mut self.springing {
            *since += by;
        }
        self.returning = self.returning.map(|(n, way, at)| (n, way, at + by));
        self.moved = self.moved.map(|(way, at)| (way, at + by));
        self
    }

    /// Whether anything still moves.
    fn is_moving(&self, now: f64) -> bool {
        let is_on = |since: f64, length: f64| now - since < length;
        self.flying
            .iter()
            .any(|flying| is_on(flying.since, FLY_MS * flying.slow))
            || self.springing.iter().any(|(.., at)| is_on(*at, SPRING_MS))
            || self.returning.is_some_and(|(.., at)| is_on(at, RETURN_MS))
            || self.moved.is_some_and(|(_, at)| is_on(at, FRESH_MS))
    }

    /// The hand takes the top card. One still on its way back goes on coming, to the hand.
    fn hold(&mut self) {
        let top = self.top();
        self.springing.retain(|(number, ..)| *number != top);
    }

    /// How far card `number` still has to come back after an undo, and how much of the way is over.
    fn coming(&self, number: usize, now: f64, room: Room) -> Option<(Pose, f64)> {
        let (_, way, since) = self.returning.filter(|(n, ..)| *n == number)?;
        let over = part(now, since, RETURN_MS);
        if over >= 1.0 {
            return None;
        }
        let come = flight::ease_out(over);
        let (width, height) = room.window;
        let (x, y, turn) = match way {
            Swipe::Left => (-1.2 * width, 0.0, -25.0),
            Swipe::Right => (1.2 * width, 0.0, 25.0),
            Swipe::Up | Swipe::Down => (0.0, -1.2 * height, 0.0),
        };
        Some((Pose { x, y, turn }.scaled(1.0 - come), come))
    }

    /// The top card, let go at `pose`, does what the app's `answer` says, or springs home without
    /// one. Gives the swipe that counts.
    fn play(
        &mut self,
        answer: Option<&Answer>,
        pose: Pose,
        (now, slow): (f64, f64),
        stage: Stage,
    ) -> Option<Swipe> {
        let top = self.top();
        self.flying
            .retain(|flying| now - flying.since < FLY_MS * flying.slow);
        self.springing.retain(|(.., at)| now - at < SPRING_MS);
        let pose = self
            .coming(top, now, stage.room)
            .map_or(pose, |(left, _)| pose.moved_by(left));
        self.returning = None;
        let is_moving = !stage.is_still;
        let springs = is_moving && !pose.is_rest();
        let thrown = answer.and_then(|answer| Some((answer.swipe()?, answer)));
        match thrown {
            None => {
                self.springing.extend(springs.then_some((top, pose, now)));
                None
            }
            Some((Swipe::Down, _)) => {
                self.springing.extend(springs.then_some((top, pose, now)));
                let way = self.thrown.pop()?;
                let back = self.top();
                self.flying.retain(|flying| flying.number != back);
                self.returning = is_moving.then_some((back, way, now));
                self.moved = is_moving.then_some((Swipe::Down, now));
                Some(Swipe::Down)
            }
            Some((way @ (Swipe::Left | Swipe::Right | Swipe::Up), answer)) => {
                if is_moving {
                    self.flying.push(Flying {
                        number: top,
                        flight: Flight::new(answer.path(), pose),
                        since: now,
                        slow,
                    });
                }
                self.moved = is_moving.then_some((way, now));
                self.thrown.push(way);
                Some(way)
            }
        }
    }

    /// The cards at `now`, the thrown ones last, with the top one where the hand has it.
    fn cards(&self, now: f64, held: Option<Pose>, room: Room) -> Vec<Card> {
        let top = self.top();
        let mut cards = Vec::new();
        for (back, depth) in [(2, 2.0), (1, 1.0), (0, 0.0)] {
            let number = top.saturating_add(back);
            let mut card = Card {
                number,
                pose: Pose::default(),
                depth,
                opacity: 1.0,
                is_up: false,
            };
            match self.moved {
                Some((Swipe::Down, at)) if back > 0 => {
                    card.depth = depth - 1.0 + flight::ease_out(part(now, at, PILE_MS));
                }
                Some((Swipe::Left | Swipe::Right | Swipe::Up, at)) if back < 2 => {
                    card.depth = depth + 1.0 - flight::ease_out(part(now, at, PILE_MS));
                }
                Some((Swipe::Left | Swipe::Right | Swipe::Up, at)) => {
                    card.opacity = part(now, at, FRESH_MS);
                }
                Some((Swipe::Down, _)) | None => {}
            }
            if let Some((_, from, at)) = self.springing.iter().find(|(n, ..)| *n == number) {
                let over = part(now, *at, SPRING_MS);
                card.pose = from.scaled(1.0 - flight::spring(over));
                card.is_up = over < 1.0;
            }
            if let Some((left, come)) = self.coming(number, now, room) {
                card.pose = left;
                card.opacity = come;
                card.is_up = true;
            }
            if let Some(pose) = held.filter(|_| back == 0) {
                card.pose = pose.moved_by(card.pose);
                card.is_up = true;
            }
            // A card stays over the ones behind it, so it is up for as long as one of them is.
            card.is_up |= cards.iter().any(|behind: &Card| behind.is_up);
            cards.push(card);
        }
        for flying in &self.flying {
            let flown = (now - flying.since) / flying.slow;
            if flown < FLY_MS {
                cards.push(Card {
                    number: flying.number,
                    pose: flying.flight.at(flown),
                    depth: 0.0,
                    opacity: 1.0,
                    is_up: true,
                });
            }
        }
        cards
    }
}

/// What a release would come to, in the numbers the rule goes by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reading {
    /// How far the card is from its press, in pixels.
    pub distance: f64,
    /// Pixels per second.
    pub speed: f64,
    /// The angle the rule reads, up from the right; `None` for a tap.
    pub degrees: Option<f64>,
    /// The way it points, when it goes far or fast enough to be read.
    pub way: Option<Swipe>,
    pub is_flick: bool,
    /// Whether it is far or fast enough.
    is_enough: bool,
}

impl Reading {
    /// The app's `answer` for a card that went `x` and `y` from its press.
    fn new(answer: &Answer, (x, y): (f64, f64)) -> Self {
        let values = answer.values;
        // The app reads an angle only once a card went far or fast enough. The ring turns before.
        let degrees = values.angle.unwrap_or_else(|| (-y).atan2(x).to_degrees());
        Self {
            distance: values.dist.unwrap_or_default(),
            speed: values.speed.unwrap_or_default(),
            degrees: (!answer.is_tap()).then_some(degrees),
            way: values.way,
            is_flick: values.flick.is_some(),
            is_enough: values.aim.is_some(),
        }
    }

    /// Whether the card went far enough to count without a flick.
    pub(crate) fn is_far(&self) -> bool {
        /// The app's `COMMIT_PX`, which it keeps to itself.
        const FAR: f64 = 90.0;
        self.distance >= FAR
    }

    /// The angle as the page writes it, in whole degrees.
    pub(crate) fn angle(&self) -> Option<String> {
        self.degrees.map(whole_degrees)
    }

    /// The two directions it is between: "right and up".
    fn between(&self) -> String {
        let degrees = self.degrees.unwrap_or_default();
        let across = if degrees.abs() < 90.0 {
            "right"
        } else {
            "left"
        };
        let along = if degrees > 0.0 { "up" } else { "down" };
        format!("{across} and {along}")
    }

    /// What letting go here would do.
    fn soon(&self) -> String {
        /// A flick's shortest length, which `card_motion.rs` keeps to itself.
        const SHORT: f64 = 36.0;
        match self.way {
            Some(Swipe::Down) => "Let go to undo.".to_string(),
            Some(way) => format!("Let go to swipe {}.", name(way)),
            None if self.is_enough => format!("Between {}. It would spring back.", self.between()),
            None if self.distance < SHORT => "Too short so far.".to_string(),
            None => "Keep going, or flick it.".to_string(),
        }
    }

    /// What letting go here did. `did` is the swipe that counted.
    fn done(&self, did: Option<Swipe>) -> String {
        let (distance, speed) = (self.distance.floor(), self.speed.floor());
        match self.way {
            Some(Swipe::Down) if did.is_some() => "Undo. The last card comes back.".to_string(),
            Some(Swipe::Down) => "That is Undo, but no card has been thrown yet.".to_string(),
            Some(way) if self.is_flick => {
                format!("Swiped {}. A flick, at {speed}px/s.", name(way))
            }
            Some(way) => format!("Swiped {}. {distance}px is far enough.", name(way)),
            None if self.is_enough => format!(
                "Sprang back. {} is between {}.",
                self.angle().unwrap_or_default(),
                self.between()
            ),
            None if self.speed >= 800.0 && self.distance < 45.0 => {
                "Sprang back. Fast, but too short for a flick.".to_string()
            }
            None if self.speed >= 800.0 => "Sprang back. Fast, but not a clean flick.".to_string(),
            None => {
                format!("Sprang back. {distance}px isn't 90, and too slow for a flick.")
            }
        }
    }
}

/// A line of [`CODE`] that ran, and what it worked out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ran {
    pub line: usize,
    pub value: Option<String>,
}

/// What runs in [`CODE`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Run {
    /// Nothing, or a tap, whose lines are left out.
    #[default]
    Idle,
    /// The move handler, over and over, while a card is held. The first line is the lit one.
    Held(Vec<Ran>),
    /// The release, once, in the order its lines ran.
    Released(Vec<Ran>),
}

impl Run {
    /// The move handler's lines, with where the card is and how it leans.
    fn held(answer: &Answer) -> Self {
        let (way, share) = answer.lean();
        let share = format!("{:.0}%", share * 100.0);
        let lean = way.map_or_else(|| share.clone(), |way| format!("{} {share}", name(way)));
        let lines = [
            ("drag.x = e.clientX", answer.values.moved.map(pair)),
            ("lean(drag", Some(lean)),
        ];
        Self::Held(
            lines
                .into_iter()
                .filter_map(|(text, value)| {
                    let line = CODE.line(text, 0)?;
                    Some(Ran { line, value })
                })
                .collect(),
        )
    }

    /// The release that gave `answer`.
    fn released(answer: &Answer) -> Self {
        if answer.is_tap() {
            return Self::Idle;
        }
        let mut lines: Vec<Ran> = Vec::new();
        for step in &answer.lines {
            let Some(line) = CODE.line(shown(*step), 0) else {
                continue;
            };
            let value = value(*step, answer);
            match lines.last_mut() {
                // The speed is worked out on the way to the flick, on the same line.
                Some(last) if last.line == line => last.value = value,
                Some(_) | None => lines.push(Ran { line, value }),
            }
        }
        Self::Released(lines)
    }
}

/// Two whole numbers, as the panel writes a point.
fn pair((x, y): (f64, f64)) -> String {
    // Adding zero turns -0 into 0.
    format!("{:.0}, {:.0}", x.round() + 0.0, y.round() + 0.0)
}

/// What `step` came to in the app's `answer`, as the panel writes it. A line that only asks has
/// nothing to say.
fn value(step: Step, answer: &Answer) -> Option<String> {
    let values = &answer.values;
    let or_null = |value: Option<String>| Some(value.unwrap_or_else(|| "null".to_string()));
    let quoted = || values.way.map(|way| format!("'{}'", name(way)));
    // A test that ends the release is the last line to run.
    let ends = || Some((answer.lines.last() == Some(&step)).to_string());
    match step {
        Step::Moved => values.moved.map(pair),
        Step::Dist => values.dist.map(|dist| dist.floor().to_string()),
        Step::Speed | Step::Asked | Step::Near => None,
        Step::Flick => or_null(values.flick.map(|speed| format!("{}px/s", speed.floor()))),
        Step::Aim => or_null(values.aim.map(pair)),
        Step::Angle => values.angle.map(whole_degrees),
        Step::Nearest | Step::Way => or_null(quoted()),
        Step::Unread | Step::Undo => ends(),
        Step::Path => values.path.map(|frames| format!("{frames} frames")),
        Step::Told => quoted(),
    }
}

/// An angle in whole degrees, from -179 to 180.
fn whole_degrees(degrees: f64) -> String {
    let whole = degrees.round();
    let whole = if whole <= -180.0 { 180.0 } else { whole + 0.0 };
    format!("{whole:.0}°")
}

/// How the line of [`CODE`] that a step ran begins.
fn shown(step: Step) -> &'static str {
    match step {
        Step::Moved => "d.x = e.clientX",
        Step::Dist => "const dist",
        Step::Speed | Step::Flick => "const f =",
        Step::Aim => "const v =",
        Step::Angle => "const a =",
        Step::Near => "const near",
        Step::Nearest => "return near",
        Step::Asked | Step::Way => "const dir =",
        Step::Unread => "if (!dir",
        Step::Undo => "if (dir === 'down')",
        Step::Path => "const frames",
        Step::Told => "tell(d.root, [0, DIRS",
    }
}

/// A direction in a sentence.
pub(crate) fn name(way: Swipe) -> &'static str {
    match way {
        Swipe::Left => "left",
        Swipe::Right => "right",
        Swipe::Up => "up",
        Swipe::Down => "down",
    }
}

/// When something was done to a card, in milliseconds on the page's clock. The app's rule goes by the
/// finger, so a busy page never makes it slower. What is drawn goes by the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Moment {
    /// When the finger did it, by the event's own time stamp.
    pub happened: f64,
    /// When the page got to it.
    pub heard: f64,
}

impl From<f64> for Moment {
    /// Something the page heard as it happened.
    fn from(now: f64) -> Self {
        Self {
            happened: now,
            heard: now,
        }
    }
}

/// A finger on the top card, in the app's hand.
#[derive(Debug)]
struct Press {
    hand: Hand,
    from: (f64, f64),
    to: (f64, f64),
    /// Where the card was when it was taken.
    start: Pose,
    /// How long after the finger's last move the page heard of it, in milliseconds.
    late: f64,
}

impl Press {
    /// `None` when the app would not take the card, or its script has yet to load.
    fn new(at: (f64, f64), at_ms: f64, start: Pose, room: Room) -> Option<Self> {
        Some(Self {
            hand: Hand::take(at, at_ms, room)?,
            from: at,
            to: at,
            start,
            late: 0.0,
        })
    }

    fn moved(&mut self, to: (f64, f64), at_ms: f64) {
        self.to = to;
        self.hand.drag(to, at_ms);
    }

    /// How far the finger is from its press.
    fn gone(&self) -> (f64, f64) {
        (self.to.0 - self.from.0, self.to.1 - self.from.1)
    }

    fn pose(&self) -> Pose {
        let (x, y) = self.gone();
        let turn = x * self.hand.turn_per_px;
        self.start.moved_by(Pose { x, y, turn })
    }

    /// Lets go where the finger is, and gives what the app says it came to.
    fn let_go(&mut self, at_ms: f64) -> (Option<Answer>, Option<Reading>) {
        let answer = self.hand.release(self.to, at_ms);
        let gone = self.gone();
        let reading = answer.as_ref().map(|answer| Reading::new(answer, gone));
        (answer, reading)
    }

    /// What letting go at `at_ms` would come to, and what runs while the card is held.
    fn reading(&self, at_ms: f64) -> Option<(Reading, Run)> {
        let answer = self.hand.would(self.to, at_ms)?;
        Some((Reading::new(&answer, self.gone()), Run::held(&answer)))
    }
}

/// All the demo shows at one moment.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sight {
    pub cards: Vec<Card>,
    /// The number of the card a press takes.
    pub top: usize,
    /// Where a played scene's finger is on the card's rest, and how much of it shows.
    pub finger: Option<((f64, f64), f64)>,
    pub reading: Option<Reading>,
    pub words: String,
    /// What runs in [`CODE`], or ran at the last release.
    pub run: Run,
    /// The swipes that counted, undos among them.
    pub log: Vec<Swipe>,
}

/// A played scene's drag.
struct Scene {
    heading: Heading,
    /// What the page says before the finger comes.
    rest: &'static str,
    /// Where the finger ends, from its press.
    to: (f64, f64),
    /// How long it takes, in milliseconds.
    ms: u32,
    /// How far down the card it presses, from 0 to 1.
    grab: f64,
    /// How many times slower than life it plays.
    slow: u32,
    /// How long it stays up after its drag, in milliseconds.
    hold: u32,
    /// What was thrown before it, and every swipe counted.
    thrown: &'static [Swipe],
    log: &'static [Swipe],
}

/// The scenes that play.
static SCENES: [Scene; YOURS] = [
    Scene {
        heading: Heading {
            name: "A throw",
            summary: "Drag a card 90px and let go, and it flies off.",
        },
        rest: "Drag the card any way you like, or press play.",
        to: (132.0, -24.0),
        ms: 750,
        grab: 0.66,
        slow: 1,
        hold: 450,
        thrown: &[],
        log: &[],
    },
    Scene {
        heading: Heading {
            name: "A flick",
            summary: "A flick counts before 90px.",
        },
        rest: "A flick left, at a quarter of its speed.",
        to: (-74.0, -9.0),
        ms: 72,
        grab: 0.3,
        slow: 4,
        hold: 20,
        thrown: &[Swipe::Right],
        log: &[Swipe::Right],
    },
    Scene {
        heading: Heading {
            name: "A corner",
            summary: "Between two directions, nothing counts.",
        },
        rest: "Now up and to the right, between the two.",
        to: (88.0, -86.0),
        ms: 750,
        grab: 0.66,
        slow: 1,
        hold: 450,
        thrown: &[Swipe::Right, Swipe::Left],
        log: &[Swipe::Right, Swipe::Left],
    },
    Scene {
        heading: Heading {
            name: "Undo",
            summary: "A throw down is Undo.",
        },
        rest: "Two cards are gone. Throw this one down.",
        to: (8.0, 124.0),
        ms: 700,
        grab: 0.34,
        slow: 1,
        hold: 450,
        thrown: &[Swipe::Right, Swipe::Left],
        log: &[Swipe::Right, Swipe::Left],
    },
];

impl Scene {
    /// How long each step moves, in milliseconds: at rest, the drag and the release.
    fn lengths(&self) -> [u32; 3] {
        /// [`FLY_MS`] in whole milliseconds.
        const FLIGHT: u32 = 420;
        [
            REST_MS,
            self.ms.saturating_mul(self.slow),
            FLIGHT.saturating_mul(self.slow),
        ]
    }

    /// The finger `ms` into its drag, a point every 8 milliseconds as a screen reports them, and
    /// the time of its last one. `None` while the app's script has yet to load.
    fn finger(&self, ms: f64, stage: Stage) -> Option<(Press, f64)> {
        /// How long passes from one move to the next, in milliseconds.
        const MOVE_MS: usize = 8;
        let Room {
            left,
            top,
            width,
            height,
            ..
        } = stage.room;
        let from = (left + width / 2.0, top + height * self.grab);
        let mut press = Press::new(from, 0.0, Pose::default(), stage.room)?;
        let mut last = 0.0;
        let end = f64::from(self.ms);
        for at in (MOVE_MS..).step_by(MOVE_MS) {
            let at = u32::try_from(at).map_or(end, f64::from).min(end);
            if at > ms || last >= end {
                break;
            }
            let part = at / end;
            // A flick is still speeding up when it lets go. A drag comes to a stop.
            let share = if self.slow > 1 {
                part * (0.6 + 0.4 * part)
            } else {
                part * part * (3.0 - 2.0 * part)
            };
            press.moved((from.0 + self.to.0 * share, from.1 + self.to.1 * share), at);
            last = at;
        }
        Some((press, last))
    }

    /// The scene `ms` after its start, with the desk as it stands and the finger that holds a card.
    fn at(&self, ms: f64, stage: Stage) -> (Sight, Desk) {
        let [rest, drag, _] = self.lengths().map(f64::from);
        let slow = f64::from(self.slow);
        let mut desk = Desk::after(self.thrown);
        let mut log = self.log.to_vec();
        let Room { left, top, .. } = stage.room;
        let finger_at = |press: &Press| (press.to.0 - left, press.to.1 - top);
        let look = |desk: &Desk, held: Option<Pose>| (desk.cards(ms, held, stage.room), desk.top());
        let dragged = ms - rest;
        let is_let_go = dragged > drag;
        let until = if is_let_go {
            f64::INFINITY
        } else {
            dragged / slow
        };
        let hand = (ms > rest).then(|| self.finger(until, stage)).flatten();
        let Some((mut press, now)) = hand else {
            let (cards, top) = look(&desk, None);
            let sight = Sight {
                cards,
                top,
                finger: None,
                reading: None,
                words: self.rest.to_string(),
                run: Run::Idle,
                log,
            };
            return (sight, desk);
        };
        if !is_let_go {
            let (reading, run) = press.reading(now).unzip();
            let (cards, top) = look(&desk, Some(press.pose()));
            let sight = Sight {
                cards,
                top,
                finger: Some((finger_at(&press), part(dragged, 0.0, FINGER_MS))),
                reading,
                words: reading.map_or_else(String::new, |reading| reading.soon()),
                run: run.unwrap_or_default(),
                log,
            };
            return (sight, desk);
        }
        let (answer, reading) = press.let_go(now);
        let did = desk.play(answer.as_ref(), press.pose(), (rest + drag, slow), stage);
        log.extend(did);
        let (cards, top) = look(&desk, None);
        let gone = part(dragged, drag, FINGER_MS);
        let sight = Sight {
            cards,
            top,
            finger: (gone < 1.0).then(|| (finger_at(&press), 1.0 - gone)),
            reading,
            words: reading.map_or_else(String::new, |reading| reading.done(did)),
            run: answer.as_ref().map_or_default(Run::released),
            log,
        };
        (sight, desk)
    }
}

/// The step's part of the timeline: every scene's steps one after the other, then the visitor's
/// turn.
pub(crate) fn stretch(scene: usize, step: usize) -> Stretch {
    let lengths = |scene: &Scene| scene.lengths().into_iter().sum::<u32>();
    let start: u32 = SCENES.iter().take(scene).map(lengths).sum();
    let steps = SCENES.get(scene).map_or([REST_MS, 0, 0], Scene::lengths);
    let before: u32 = steps.iter().take(step).sum();
    let from = start.saturating_add(before);
    let length = steps.get(step).copied().unwrap_or_default();
    Stretch {
        from,
        to: from.saturating_add(length),
    }
}

/// Whether `time`, in milliseconds on the timeline, is in the visitor's turn.
pub(crate) fn is_yours(time: f64) -> bool {
    time > f64::from(stretch(YOURS, 0).from)
}

/// What a played scene shows at `time`, in milliseconds on the timeline, and the desk as it stands.
fn played(time: f64, stage: Stage) -> Option<(Sight, Desk)> {
    let (index, scene) = SCENES
        .iter()
        .enumerate()
        .find(|(index, _)| time <= f64::from(stretch(*index, 2).to))?;
    let start = f64::from(stretch(index, 0).from);
    let (sight, desk) = scene.at(time - start, stage);
    Some((sight, desk.shifted(start)))
}

/// What the page shows at `time`, in milliseconds on the timeline. The visitor's turn is drawn from
/// `turn`, at `now` on the page's clock.
pub(crate) fn sight(time: f64, stage: Stage, turn: &Turn, now: f64) -> Sight {
    played(time, stage).map_or_else(|| turn.sight(now, stage), |(sight, _)| sight)
}

/// The visitor's turn. Its times are on the page's clock, in milliseconds.
#[derive(Debug)]
pub(crate) struct Turn {
    desk: Desk,
    log: Vec<Swipe>,
    press: Option<Press>,
    reading: Option<Reading>,
    /// What the last release did.
    done: Option<String>,
    run: Run,
}

impl Default for Turn {
    fn default() -> Self {
        Self::of(Desk::after(&[Swipe::Right]))
    }
}

impl Turn {
    fn of(desk: Desk) -> Self {
        Self {
            desk,
            log: Vec::new(),
            press: None,
            reading: None,
            done: None,
            run: Run::Idle,
        }
    }

    /// The turn of a visitor who takes a card off a scene at `time`, in milliseconds on the
    /// timeline: the same desk, with whatever moves on it still moving.
    pub(crate) fn taken(time: f64, stage: Stage, now: f64) -> Option<Self> {
        let (_, desk) = played(time, stage)?;
        Some(Self::of(desk.shifted(now - time)))
    }

    /// Whether a finger holds a card.
    pub(crate) fn is_held(&self) -> bool {
        self.press.is_some()
    }

    /// Whether anything changes by itself from here.
    pub(crate) fn is_moving(&self, now: f64) -> bool {
        self.is_held() || self.desk.is_moving(now)
    }

    /// A finger takes the top card at `at`, a client point, from where it stands, `start`.
    pub(crate) fn take(
        &mut self,
        at: (f64, f64),
        when: impl Into<Moment>,
        start: Pose,
        room: Room,
    ) {
        let Moment { happened, heard } = when.into();
        self.desk.hold();
        // What is left of a way back is the desk's to add.
        let start = self
            .desk
            .coming(self.desk.top(), heard, room)
            .map_or(start, |(left, _)| start.moved_by(left.scaled(-1.0)));
        self.press = Press::new(at, happened, start, room);
        self.reading = None;
        self.done = None;
        self.run = Run::Idle;
    }

    /// The finger moved to `at`.
    pub(crate) fn drag(&mut self, at: (f64, f64), when: impl Into<Moment>) {
        let Moment { happened, heard } = when.into();
        if let Some(press) = &mut self.press {
            press.moved(at, happened);
            press.late = heard - happened;
        }
    }

    /// The finger lets go at `at`, and the app decides.
    pub(crate) fn let_go(&mut self, at: (f64, f64), when: impl Into<Moment>, stage: Stage) {
        let Moment { happened, heard } = when.into();
        let Some(mut press) = self.press.take() else {
            return;
        };
        press.to = at;
        let (answer, reading) = press.let_go(happened);
        let did = self
            .desk
            .play(answer.as_ref(), press.pose(), (heard, 1.0), stage);
        if let Some(reading) = reading.filter(|reading| reading.degrees.is_some()) {
            self.reading = Some(reading);
            self.done = Some(reading.done(did));
            self.run = answer.as_ref().map_or_default(Run::released);
        }
        self.log.extend(did);
    }

    /// Something took the finger away, so the card springs home.
    pub(crate) fn cancel(&mut self, now: f64, stage: Stage) {
        if let Some(press) = self.press.take() {
            self.desk.play(None, press.pose(), (now, 1.0), stage);
        }
    }

    /// What the visitor's turn shows at `now`.
    pub(crate) fn sight(&self, now: f64, stage: Stage) -> Sight {
        let held = self.press.as_ref();
        // A press that has yet to leave the tap's reach reads as none. The wait since the last move
        // counts from when the page heard it, or a late move would read as a finger at rest.
        let (live, run) = held
            .and_then(|press| press.reading(now - press.late))
            .unzip();
        let live = live.filter(|reading| reading.degrees.is_some());
        let words = live
            .map(|reading| reading.soon())
            .or_else(|| self.done.clone())
            .unwrap_or_else(|| INVITE.to_string());
        Sight {
            cards: self.desk.cards(now, held.map(Press::pose), stage.room),
            top: self.desk.top(),
            finger: None,
            reading: live.or(self.reading),
            words,
            run: run.unwrap_or_else(|| self.run.clone()),
            log: self.log.clone(),
        }
    }
}

/// The demo's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Zwipe;

impl Script for Zwipe {
    const PLACES_CODE: bool = true;
    const RESUMES: bool = true;

    fn scene(index: usize) -> Option<Heading> {
        const YOUR_TURN: Heading = Heading {
            name: "Your turn",
            summary: "Zwipe's swipe, on your drag.",
        };
        if index == YOURS {
            return Some(YOUR_TURN);
        }
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        /// How long a release stays up: its lines light one after the other, then time to read.
        const RELEASE_MS: u32 = 3700;
        let steps = if scene == YOURS { 1 } else { 3 };
        Self::scene(scene).filter(|_| step < steps)?;
        let moving = stretch(scene, step).length();
        let hold = match (SCENES.get(scene), step) {
            (Some(_), 0) => 1300,
            (Some(played), 1) => played.hold,
            (Some(_), _) => RELEASE_MS.saturating_sub(moving),
            (None, _) => EASE,
        };
        Some(Cue {
            code: &CODE,
            line: None,
            moving,
            reading: moving.saturating_add(hold).saturating_sub(EASE),
        })
    }
}

#[cfg(test)]
mod tests;
