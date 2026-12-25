//! What the Rustmas and Sharpmas demo draws over its code, worked out from the time and the width:
//! a lane for each language with the solver and Advent of Code between them.

use std::f64::consts::PI;

use crate::components::demo_motion::Moment;

/// The sample input. Part one adds it up, part two adds the two largest.
const NUMBERS: [u32; 6] = [7, 12, 3, 9, 4, 8];
/// Where the two largest are.
const LARGEST: [usize; 2] = [1, 3];
/// What part two comes to when it is wrong.
const WRONG: u32 = 22;

/// How a mark is painted. Each has its colors in main.css.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    Plain,
    Muted,
    Good,
    Bad,
    Accent,
}

impl Tone {
    /// Its class.
    pub(crate) const fn class(self) -> &'static str {
        match self {
            Self::Plain => "advent-plain",
            Self::Muted => "advent-muted",
            Self::Good => "advent-good",
            Self::Bad => "advent-bad",
            Self::Accent => "advent-accent",
        }
    }
}

/// How large text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Size {
    Small,
    Body,
    Number,
    Name,
}

impl Size {
    /// Its class.
    pub(crate) const fn class(self) -> &'static str {
        match self {
            Self::Small => "advent-small-text",
            Self::Body => "advent-body-text",
            Self::Number => "advent-number",
            Self::Name => "advent-name",
        }
    }
}

/// Which side of its place text stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    Start,
    Middle,
    End,
}

impl Anchor {
    /// Its `text-anchor`.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Middle => "middle",
            Self::End => "end",
        }
    }
}

/// The box a text sits on: a plain one with `tint` of `tone` over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ground {
    tone: Tone,
    tint: f64,
}

impl Ground {
    /// The class of the color its text takes.
    pub(crate) const fn class(self) -> &'static str {
        match self.tone {
            Tone::Plain | Tone::Muted => "advent-on-plain",
            Tone::Good => "advent-on-good",
            Tone::Bad => "advent-on-bad",
            Tone::Accent => "advent-on-accent",
        }
    }

    /// How much of that color its text has. It has all of it a little before the box does: a step
    /// can stop as a tint starts to go, and its text has to read there too.
    pub(crate) fn ink(self) -> f64 {
        /// The tint that takes the whole color. That step stops just above it.
        const WHOLE: f64 = 0.85;
        over(self.tint, 0.0, WHOLE)
    }
}

/// One thing in the picture, placed in pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Mark {
    /// A rounded box around `x` and `y`, `squash` of its height tall.
    Box {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        squash: f64,
        tone: Tone,
        shown: f64,
    },
    /// The bar over an answer that isn't sent.
    Bar {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        shown: f64,
    },
    Text {
        x: f64,
        y: f64,
        words: String,
        size: Size,
        tone: Tone,
        /// The box it sits on, or nothing for the page.
        ground: Option<Ground>,
        anchor: Anchor,
        shown: f64,
    },
    Star {
        x: f64,
        y: f64,
        radius: f64,
        /// The lit star's size, as a part of `radius`.
        pop: f64,
        lit: f64,
    },
    /// One of the dots of a solver at work.
    Dot { x: f64, y: f64, shown: f64 },
}

/// `part` of the way from `from` to `to`.
fn mix(from: f64, to: f64, part: f64) -> f64 {
    (to - from).mul_add(part, from)
}

/// How much of the time from `from` to `to` is over, from 0 to 1.
fn over(time: f64, from: f64, to: f64) -> f64 {
    ((time - from) / (to - from)).clamp(0.0, 1.0)
}

/// The same, eased at both ends.
pub(crate) fn span(time: f64, from: f64, to: f64) -> f64 {
    let part = over(time, from, to);
    if part < 0.5 {
        4.0 * part.powi(3)
    } else {
        1.0 - 2.0f64.mul_add(-part, 2.0).powi(3) / 2.0
    }
}

/// Up from 0 to 1 and back over the time from `from` to `to`.
fn bump(time: f64, from: f64, to: f64) -> f64 {
    (PI * over(time, from, to)).sin()
}

/// The size of something that pops in at `from`: up from 0, a little past 1 and back to it.
fn pop(time: f64, from: f64) -> f64 {
    /// How far past 1 it goes. This much is a tenth.
    const PAST: f64 = 1.70158;
    let left = over(time, from, from + 0.5) - 1.0;
    (PAST + 1.0).mul_add(left.powi(3), PAST.mul_add(left.powi(2), 1.0))
}

/// A time, with the page turned from the picture to the two languages as far as it is by then.
impl From<f64> for Moment {
    fn from(time: f64) -> Self {
        Self {
            time,
            turn: span(time, 33.0, 34.4),
        }
    }
}

/// The picture at a width: its sizes, narrow and wide, and the marks drawn so far.
struct Picture {
    time: f64,
    /// How far the page has turned from the picture to the two languages.
    turn: f64,
    width: f64,
    gap: f64,
    is_narrow: bool,
    marks: Vec<Mark>,
}

/// The sizes of what a lane holds.
struct Sizes {
    /// An input number's width, height and the gap between two.
    number: (f64, f64, f64),
    /// Where the input stands.
    input: f64,
    /// Where the lanes' copies of the input stand.
    lane: f64,
    /// Where the two parts stand.
    rows: [f64; 2],
    answer: (f64, f64),
    star: f64,
    /// Where the language's name starts out.
    name: f64,
    solver: (f64, f64, f64),
    door: (f64, f64),
}

const WIDE: Sizes = Sizes {
    number: (44.0, 34.0, 8.0),
    input: TOP,
    lane: 92.0,
    rows: [158.0, 212.0],
    answer: (60.0, 38.0),
    star: 12.0,
    name: 20.0,
    solver: (92.0, 214.0, 46.0),
    door: (170.0, 34.0),
};

const NARROW: Sizes = Sizes {
    number: (24.0, 26.0, 4.0),
    input: 16.0,
    lane: 84.0,
    rows: [178.0, 246.0],
    answer: (42.0, 32.0),
    star: 9.0,
    name: 52.0,
    solver: (84.0, 150.0, 40.0),
    door: (128.0, 34.0),
};

/// Advent of Code stands on this line, and so do a wide page's input and the last scene's names.
const TOP: f64 = 20.0;

impl Picture {
    const fn sizes(&self) -> &'static Sizes {
        if self.is_narrow { &NARROW } else { &WIDE }
    }

    /// An input number's width, height and the gap between two, small enough for a lane to hold six.
    fn number_size(&self) -> (f64, f64, f64) {
        let (width, height, gap) = self.sizes().number;
        let lane = (self.width - self.gap) / 2.0;
        (width.min(5.0f64.mul_add(-gap, lane) / 6.0), height, gap)
    }

    /// `narrow` or `wide`, by the picture's width.
    const fn pick(&self, narrow: f64, wide: f64) -> f64 {
        if self.is_narrow { narrow } else { wide }
    }

    const fn body(&self) -> Size {
        if self.is_narrow {
            Size::Small
        } else {
            Size::Body
        }
    }

    fn span(&self, from: f64, to: f64) -> f64 {
        span(self.time, from, to)
    }

    /// How much of the picture shows where the panels go once the page turns. It is gone before
    /// they are over it, also when a step by hand turns the page ahead of the time.
    fn uncovered(&self) -> f64 {
        1.0 - over(self.turn, 0.0, 0.3)
    }

    /// How much of the parts and of what checks them shows.
    fn on_show(&self) -> f64 {
        (1.0 - self.span(32.5, 33.1)) * self.uncovered()
    }

    /// Words on the page.
    fn text(
        &mut self,
        (x, y): (f64, f64),
        words: impl Into<String>,
        (size, tone): (Size, Tone),
        anchor: Anchor,
        shown: f64,
    ) {
        if shown > 0.01 {
            self.marks.push(Mark::Text {
                x,
                y,
                words: words.into(),
                size,
                tone,
                ground: None,
                anchor,
                shown,
            });
        }
    }

    /// Words in the middle of a box.
    fn boxed(
        &mut self,
        (x, y): (f64, f64),
        words: impl Into<String>,
        size: Size,
        ground: Ground,
        shown: f64,
    ) {
        if shown > 0.01 {
            self.marks.push(Mark::Text {
                x,
                y,
                words: words.into(),
                size,
                tone: Tone::Plain,
                ground: Some(ground),
                anchor: Anchor::Middle,
                shown,
            });
        }
    }

    fn panel(&mut self, (x, y): (f64, f64), size: (f64, f64), tone: Tone, shown: f64) {
        self.squashed((x, y), size, tone, shown, 1.0);
    }

    fn squashed(
        &mut self,
        (x, y): (f64, f64),
        (width, height): (f64, f64),
        tone: Tone,
        shown: f64,
        squash: f64,
    ) {
        if shown > 0.01 {
            self.marks.push(Mark::Box {
                x,
                y,
                width,
                height,
                squash,
                tone,
                shown,
            });
        }
    }

    /// An input number. `lit` of its fill is the accent.
    fn number(&mut self, (x, y): (f64, f64), value: u32, lit: f64, shown: f64) {
        let (width, height, _) = self.number_size();
        let size = if self.is_narrow {
            Size::Small
        } else {
            Size::Number
        };
        self.panel((x, y), (width, height), Tone::Plain, shown);
        self.panel((x, y), (width, height), Tone::Accent, lit * shown);
        let ground = Ground {
            tone: Tone::Accent,
            tint: lit,
        };
        self.boxed((x, y), value.to_string(), size, ground, shown);
    }

    /// Where input number `i` stands in a row around `middle`.
    fn number_x(&self, i: u32, middle: f64) -> f64 {
        let (width, _, gap) = self.number_size();
        (f64::from(i) - 2.5).mul_add(width + gap, middle)
    }

    /// An answer: a plain tile with `mixed` of `tone` over it.
    fn answer(&mut self, at: (f64, f64), value: u32, (tone, mixed): (Tone, f64), look: (f64, f64)) {
        let (shown, squash) = look;
        let size = self.sizes().answer;
        self.squashed(at, size, Tone::Plain, shown, squash);
        self.squashed(at, size, tone, mixed * shown, squash);
        let ground = Ground { tone, tint: mixed };
        // The number turns over with its tile.
        let shown = shown * over(squash, 0.4, 0.9);
        self.boxed(at, value.to_string(), Size::Number, ground, shown);
    }

    /// A star in its place, with `lit` of the lit one over it at `pop` of its size.
    fn star(&mut self, (x, y): (f64, f64), radius: f64, lit: f64, pop: f64) {
        self.marks.push(Mark::Star {
            x,
            y,
            radius,
            pop,
            lit: lit.clamp(0.0, 1.0),
        });
    }

    /// The input over the middle, which goes to both lanes and then into the solver.
    fn input(&mut self) {
        let middle = self.width / 2.0;
        let label = if self.is_narrow {
            0.0
        } else {
            (1.0 - self.span(15.0, 16.3)) * self.uncovered()
        };
        let left = self.number_x(0, middle) - self.number_size().0 / 2.0 - 10.0;
        let ink = (Size::Body, Tone::Muted);
        self.text((left, self.sizes().input), "Input", ink, Anchor::End, label);
        for (i, value) in (0u32..).zip(NUMBERS) {
            let late = f64::from(i) * 0.08;
            let into = self.span(16.0 + late, 17.0 + late);
            let at = (
                mix(
                    self.number_x(i, middle),
                    (f64::from(i) - 2.5).mul_add(12.0, middle),
                    into,
                ),
                mix(self.sizes().input, self.sizes().solver.0, into),
            );
            let shown = (1.0 - over(into, 0.55, 0.95)) * self.uncovered();
            self.number(at, value, 0.0, shown);
        }
    }

    /// A lane's own copy of the input: added up for part one, its two largest for part two.
    fn copy(&mut self, side: f64, lane: f64) {
        let kept = (1.0 - self.span(15.0, 15.8)) * self.uncovered();
        if self.time <= 1.0 || kept < 0.01 {
            return;
        }
        let time = self.time;
        let settled = 1.0 - self.span(10.8, 11.6);
        for ((i, place), value) in (0u32..).zip(0usize..).zip(NUMBERS) {
            let order = f64::from(if side < 0.0 {
                i
            } else {
                5u32.saturating_sub(i)
            });
            let gone = self.span(order.mul_add(0.1, 1.0), order.mul_add(0.1, 2.0));
            let turn = f64::from(i).mul_add(0.62, 3.2);
            let added = over(time, turn, turn + 0.3) * (1.0 - self.span(7.2, 7.8));
            let rank = (0u32..).zip(LARGEST).find(|(_, at)| *at == place);
            let (picked, hushed) = match rank {
                Some((rank, _)) => {
                    let start = f64::from(rank).mul_add(0.7, 8.0);
                    (self.span(start, start + 0.7) * settled, 0.0)
                }
                None => (0.0, self.span(7.8, 8.5) * settled),
            };
            let lift = 8.0f64.mul_add(bump(time, turn, turn + 0.8), 8.0 * picked);
            let middle = self.width / 2.0;
            let at = (
                mix(self.number_x(i, middle), self.number_x(i, lane), gone),
                mix(self.sizes().input, self.sizes().lane, gone) - lift,
            );
            let shown = kept * 0.6f64.mul_add(-hushed, 1.0) * (gone * 8.0).min(1.0);
            self.number(at, value, added.max(picked), shown);
        }
    }

    /// What a part shows as its answer.
    fn value(&self, part: Part) -> u32 {
        let time = self.time;
        match part {
            Part::One => (0u32..)
                .zip(NUMBERS)
                .filter(|(i, _)| time >= f64::from(*i).mul_add(0.62, 3.4))
                .map(|(_, value)| value)
                .sum(),
            Part::Two if time < 8.5 => 0,
            Part::Two if time < 9.3 => 12,
            Part::Two if self.span(26.2, 27.0) > 0.5 => WRONG,
            Part::Two => part.answer(),
        }
    }

    /// One part in one lane: its answer, the solver's beside it, the copy sent in, its verdict
    /// and its star.
    fn part(&mut self, part: Part, side: f64, name: &str) {
        let sizes = self.sizes();
        let (width, height) = sizes.answer;
        let (y, times) = match part {
            Part::One => (sizes.rows[0], ONE),
            Part::Two => (sizes.rows[1], TWO),
        };
        let is_two = part == Part::Two;
        let two = |value: f64| if is_two { value } else { 0.0 };
        let middle = self.width / 2.0;
        let picture = self.on_show();
        let check = self.span(15.0, 16.3);
        let wrong = two(self.span(26.2, 27.0));
        let bad = two(self.span(27.6, 28.2));
        let near = self.gap / 2.0 + width / 2.0 + self.pick(8.0, 10.0);
        let far = near + width + self.pick(14.0, 28.0);
        let at = |distance: f64| side.mul_add(distance, middle);

        // Both languages land on the same answer.
        let matched = self.span(times.matched, times.matched + 0.8) * (1.0 - check);
        let good = (Size::Number, Tone::Good);
        if side < 0.0 {
            self.text((middle, y), "=", good, Anchor::Middle, matched * picture);
        }

        // The solver's own answer comes in beside it.
        let came = self.span(times.solved, times.solved + 1.1);
        let judged = self.span(times.solved + 1.1, times.solved + 1.6);
        let agreed = judged * (1.0 - wrong);
        if came > 0.0 {
            let from = (mix(middle, at(near), came), mix(sizes.solver.0, y, came));
            let shown = (came * 5.0).min(1.0) * picture;
            self.answer(from, part.answer(), (Tone::Accent, 1.0), (shown, 1.0));
            let between = (at(f64::midpoint(near, far)), y);
            self.text(between, "=", good, Anchor::Middle, agreed * picture);
            let ink = (Size::Number, Tone::Bad);
            self.text(between, "≠", ink, Anchor::Middle, bad * picture);
        }

        // The copy that goes to Advent of Code once the solver agrees.
        let own = at(mix(near, far, check));
        let sent = self.span(times.sent, times.sent + 1.3);
        if sent > 0.0 && sent < 1.0 {
            let left = 1.0 - sent;
            let bend = at(sizes.door.0 / 2.0 + self.pick(50.0, 130.0));
            let door = at(sizes.door.0 / 2.0 - 20.0);
            let curve = |from: f64, by: f64, to: f64| {
                (left * left).mul_add(from, (2.0 * left * sent).mul_add(by, sent * sent * to))
            };
            let place = (curve(own, bend, door), curve(y, TOP, TOP));
            let shown = (left * 6.0).min(1.0);
            self.answer(place, part.answer(), (Tone::Good, 1.0), (shown, 1.0));
        }

        // The lane's own. The wrong one pushes up, meets a bar and settles back.
        let push = two(bump(self.time, 28.8, 29.8)) * self.pick(2.0, 4.0);
        let turning = two(1.0 - 2.0f64.mul_add(wrong, -1.0).abs());
        let shown = self.span(times.began, times.began + 0.5) * picture;
        let look = if bad > 0.0 {
            (Tone::Bad, bad)
        } else {
            (Tone::Good, matched.max(agreed))
        };
        let squash = 0.85f64.mul_add(-turning, 1.0);
        self.answer((own, y - push), self.value(part), look, (shown, squash));
        let bar = two(self.span(28.6, 29.0) * (1.0 - self.span(31.6, 32.3)));
        if bar > 0.01 {
            self.marks.push(Mark::Bar {
                x: own,
                y: y - height / 2.0 - self.pick(3.5, 6.0),
                width: width * bar,
                height: self.pick(3.0, 4.0),
                shown: bar * picture,
            });
        }

        // Beside the star on a wide page, above the tiles on a phone.
        let (edge, anchor) = if side < 0.0 {
            (0.0, Anchor::Start)
        } else {
            (self.width, Anchor::End)
        };
        let star = sizes.star;
        let (x, line) = if self.is_narrow {
            (edge, y - 31.0)
        } else {
            (side.mul_add(-2.0f64.mul_add(star, 18.0), edge), y)
        };
        let label = part.label();
        let letters = self.body();
        self.text((x, line), label, (letters, Tone::Plain), anchor, picture);
        // Both labels are eight characters.
        let after = side.mul_add(-self.pick(65.6, 79.2), x);
        let verdict = agreed * picture;
        let ink = (letters, Tone::Good);
        self.text((after, line), "correct", ink, anchor, verdict);
        let refused = if self.is_narrow {
            "high"
        } else {
            "high, not sent"
        };
        let ink = (letters, Tone::Bad);
        self.text((after, line), refused, ink, anchor, bad * picture);

        self.taken(part, side, name, y, times.sent + 1.3);
    }

    /// A part's star: lit when Advent of Code takes the answer at `taken`, out for the wrong one,
    /// and both beside the language's name at the end.
    fn taken(&mut self, part: Part, side: f64, name: &str, y: f64, taken: f64) {
        let is_two = part == Part::Two;
        let two = |value: f64| if is_two { value } else { 0.0 };
        let wrong = two(self.span(26.2, 27.0));
        let turned = self.turn;
        let again = two(over(self.time, 34.1, 34.3));
        let lit = over(self.time, taken, taken + 0.2) * (1.0 - wrong) + again;
        let lights = if is_two && self.time > 33.0 {
            34.1
        } else {
            taken
        };
        let pop = pop(self.time, lights);
        let radius = self.sizes().star;
        let letters: f64 = name.chars().map(|_| 10.8).sum();
        let beside = letters + 24.0 + two(30.0);
        let edge = if side < 0.0 { 0.0 } else { self.width };
        let place = (
            side.mul_add(-mix(radius + 1.0, beside, turned), edge),
            mix(y, TOP, turned),
        );
        self.star(place, mix(radius, 10.0, turned), lit, pop);
    }

    /// The solver and Advent of Code. Drawn last, so tiles slip in and out from behind them.
    fn middle(&mut self) {
        let sizes = self.sizes();
        let middle = self.width / 2.0;
        let picture = self.on_show();
        let here = self.span(15.6, 16.6) * picture;
        let busy = over(self.time, 17.4, 17.8) * (1.0 - over(self.time, 19.2, 19.6));
        let (y, width, height) = sizes.solver;
        self.panel((middle, y), (width, height), Tone::Accent, here);
        let words = if self.is_narrow {
            "The solver"
        } else {
            "Independent solver"
        };
        let size = self.body();
        let ground = |tone| Ground { tone, tint: 1.0 };
        let at = (middle, 6.0f64.mul_add(-busy, y));
        self.boxed(at, words, size, ground(Tone::Accent), here);
        if busy > 0.01 {
            for dot in 0..3u32 {
                let place = f64::from(dot);
                let beat = self.time.mul_add(7.0, -place).sin().max(0.0);
                self.marks.push(Mark::Dot {
                    x: (place - 1.0).mul_add(12.0, middle),
                    y: y + 12.0,
                    shown: busy * 0.7f64.mul_add(beat, 0.3),
                });
            }
        }
        let door = self.span(17.4, 18.2) * picture;
        self.panel((middle, TOP), sizes.door, Tone::Plain, door);
        let place = (middle, TOP);
        self.boxed(place, "Advent of Code", size, ground(Tone::Plain), door);
    }
}

/// One of a day's two parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    One,
    Two,
}

impl Part {
    const fn label(self) -> &'static str {
        match self {
            Self::One => "Part one",
            Self::Two => "Part two",
        }
    }

    /// The right answer for [`NUMBERS`].
    const fn answer(self) -> u32 {
        match self {
            Self::One => 43,
            Self::Two => 21,
        }
    }
}

/// When a part starts, matches across the lanes, hears from the solver and is sent, in seconds.
struct Times {
    began: f64,
    matched: f64,
    solved: f64,
    sent: f64,
}

const ONE: Times = Times {
    began: 3.0,
    matched: 11.0,
    solved: 19.9,
    sent: 22.2,
};

const TWO: Times = Times {
    began: 7.6,
    matched: 11.5,
    solved: 19.4,
    sent: 23.9,
};

/// Everything in the picture at `now`, back to front, in a box `width` pixels wide with
/// `gap` between its lanes. `names` are the languages, left lane first.
pub(crate) fn marks(
    now: impl Into<Moment>,
    width: f64,
    gap: f64,
    is_narrow: bool,
    names: [&str; 2],
) -> Vec<Mark> {
    let Moment { time, turn } = now.into();
    let mut picture = Picture {
        time,
        turn,
        width,
        gap,
        is_narrow,
        marks: Vec::new(),
    };
    picture.input();
    for (side, name) in [-1.0, 1.0].into_iter().zip(names) {
        let (edge, anchor) = if side < 0.0 {
            (0.0, Anchor::Start)
        } else {
            (width, Anchor::End)
        };
        let y = mix(picture.sizes().name, TOP, turn);
        let ink = (Size::Name, Tone::Plain);
        picture.text((edge, y), name, ink, anchor, 1.0);
        let lane = f64::midpoint(width, side * f64::midpoint(width, gap));
        picture.copy(side, lane);
        picture.part(Part::One, side, name);
        picture.part(Part::Two, side, name);
    }
    picture.middle();
    picture.marks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(time: f64, width: f64) -> Vec<Mark> {
        let is_narrow = width < 736.0;
        let gap = if is_narrow { 16.0 } else { 28.0 };
        marks(time, width, gap, is_narrow, ["Rust", "C#"])
    }

    fn words(time: f64) -> Vec<String> {
        let text = |mark| match mark {
            Mark::Text { words, .. } => Some(words),
            _ => None,
        };
        at(time, 1352.0).into_iter().filter_map(text).collect()
    }

    fn lit(time: f64) -> usize {
        let is_lit = |mark: &&Mark| matches!(mark, Mark::Star { lit, .. } if *lit > 0.99);
        at(time, 1352.0).iter().filter(is_lit).count()
    }

    #[test]
    fn the_answers_are_what_the_parts_say_they_add_up_to() {
        assert_eq!(NUMBERS.iter().sum::<u32>(), Part::One.answer());
        let mut sorted = NUMBERS;
        sorted.sort_unstable();
        assert_eq!(sorted[4] + sorted[5], Part::Two.answer());
        let largest: u32 = LARGEST.iter().map(|at| NUMBERS[*at]).sum();
        assert_eq!(largest, Part::Two.answer());
        assert_ne!(WRONG, Part::Two.answer());
    }

    #[test]
    fn a_star_is_lit_only_for_an_answer_that_was_sent() {
        assert_eq!(lit(15.0), 0, "before the check");
        assert_eq!(lit(26.2), 4, "all four sent");
        assert_eq!(lit(31.4), 2, "part two wrong in both");
        assert_eq!(lit(48.0), 4, "at the end");
    }

    #[test]
    fn a_wrong_answer_never_says_it_is_correct() {
        let words = words(31.4);
        let count = |text: &str| words.iter().filter(|word| *word == text).count();
        assert_eq!(count("correct"), 2);
        assert_eq!(count("high, not sent"), 2);
        assert_eq!(count("22"), 2);
    }

    #[test]
    fn everything_stays_inside_the_picture() {
        for width in [272.0, 342.0, 735.0, 736.0, 1352.0] {
            for tenth in 0..=480u32 {
                for mark in at(f64::from(tenth) / 10.0, width) {
                    if let Mark::Box { x, width: wide, .. } = mark {
                        assert!(x - wide / 2.0 >= 0.0, "{mark:?} at {width}");
                        assert!(x + wide / 2.0 <= width, "{mark:?} at {width}");
                    }
                }
            }
        }
    }
}
