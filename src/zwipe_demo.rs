//! The scenes of the Zwipe page's demo: a deck's targets beside the cards up next, and the lines of
//! Zwipe that move the cards as the deck changes. The deck, its swipes and its cards are data, and
//! what each kind of card is short on and how the row is ordered is worked out from them by Zwipe's
//! own rules, in [`crate::zwipe_pick`].
//!
//! The deck and the swipes are an example, and how well each card suits the commander is made up.
//! Zwipe has those scores from its synergy data.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use crate::components::demo_motion::Stretch;
use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;
use crate::zwipe_pick::{
    self, BoardCounts, DeckProfile, DeckSwipe, Shortfalls, SwipeOutcome, TargetKind, TargetRole,
};

/// What a deck is short on, and how hard that pulls.
static SHORT: Excerpt = Excerpt {
    file: "deck/role_lifts.rs",
    lang: "rust",
    code: "const FULL_PULL_CARDS: f64 = 6.0;

// ... in shortfalls, for the whole deck
let fullness = (count(counts.cards) / f64::from(size.max(1))).min(1.0);

fn shortfall(target: i32, held: i64, fullness: f64) -> f64 {
    if target <= 0 {
        return 0.0;
    }
    let target = f64::from(target);
    ((target * fullness - count(held)) / target).clamp(0.0, 1.0)
}

fn pull(share: f64, target: Option<i32>) -> f64 {
    let missing = share * f64::from(target.unwrap_or(0));
    share * (missing / FULL_PULL_CARDS).clamp(0.0, 1.0).powi(2)
}",
};

/// Which way today's swipes lean.
static LEAN: Excerpt = Excerpt {
    file: "deck/role_lifts.rs",
    lang: "rust",
    code: "pub const SWIPE_WINDOW: usize = 50;
const LEAN_SHRINK: f64 = 10.0;

// ... in leans, with today's swipes
swipes.sort_by_key(|swipe| std::cmp::Reverse(swipe.at));
swipes.truncate(SWIPE_WINDOW);
// ...
let usual = all.added / all.swipes;

// ... then for each role
let lean = (tally.added - usual * tally.swipes) / (tally.swipes + LEAN_SHRINK);
let lean = if short.roles.contains_key(&role) {
    lean.max(0.0)
} else {
    lean
};
(lean != 0.0).then_some((role, lean))",
};

/// Both, added to a card's score.
static SCORE: Excerpt = Excerpt {
    file: "card/mod.rs",
    lang: "rust",
    code: "const W_SHORT: f64 = 0.5;
const W_LEAN: f64 = 0.2;

// ... in push_score, added to how well a card suits the commander
if let Some((lands, roles, leans)) = &lifts {
    qb.push(format!(
        \" + (SELECT {W_SHORT} * short \\
           + {W_LEAN} * GREATEST(lean, CASE WHEN short > 0 THEN 0 ELSE -1 END) \\
         FROM (SELECT GREATEST(CASE WHEN latest_cards.type_line ILIKE '%land%' THEN \"
    ));
    qb.push_bind(*lands);
    // ...
}",
};

/// The lines of the longest excerpt, which the code's box is sized to.
pub(crate) const LINES: usize = 17;

/// A line of code and when it starts running, in milliseconds.
#[derive(Debug)]
struct Lit {
    from: u32,
    code: &'static Excerpt,
    /// How the line starts.
    line: &'static str,
}

const fn lit_from(from: u32, code: &'static Excerpt, line: &'static str) -> Lit {
    Lit { from, code, line }
}

/// The running lines, each lit until the next. They change inside a step as well as between two.
static LIT: [Lit; 13] = [
    lit_from(0, &SHORT, "let fullness"),
    lit_from(2400, &SHORT, "((target * fullness"),
    lit_from(4700, &SHORT, "let missing"),
    lit_from(5400, &SHORT, "share * (missing"),
    lit_from(9900, &LEAN, "swipes.truncate"),
    lit_from(12_200, &LEAN, "let usual"),
    lit_from(13_200, &LEAN, "let lean = (tally.added"),
    lit_from(14_400, &LEAN, "lean.max(0.0)"),
    lit_from(15_500, &LEAN, "(lean != 0.0)"),
    lit_from(18_400, &SCORE, "\" + (SELECT {W_SHORT}"),
    lit_from(21_600, &SCORE, "+ {W_LEAN}"),
    lit_from(23_400, &SCORE, "\" + (SELECT {W_SHORT}"),
    lit_from(25_800, &SCORE, "+ {W_LEAN}"),
];

/// The code on show at `time`, in milliseconds, and the index of its running line.
pub(crate) fn lit(time: f64) -> Option<(&'static Excerpt, usize)> {
    let lit = LIT.iter().rfind(|lit| f64::from(lit.from) <= time)?;
    Some((lit.code, lit.code.line(lit.line, 0)?))
}

/// A step of a scene.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Step {
    /// The part of the timeline it plays.
    pub stretch: Stretch,
    /// Where the step buttons stop, in milliseconds: before the picture starts to leave, in a
    /// scene's last step, and the end of the stretch in the others.
    pub rest: u32,
}

const fn step(from: u32, to: u32) -> Step {
    leaving(from, to, to)
}

/// A step that ends with its scene's picture on its way out, from some time after `rest`.
const fn leaving(from: u32, rest: u32, to: u32) -> Step {
    Step {
        stretch: Stretch { from, to },
        rest,
    }
}

/// A scene: what its button and its summary say, and its steps.
#[derive(Debug)]
struct Scene {
    heading: Heading,
    steps: &'static [Step],
}

/// The scenes in the order they play.
static SCENES: [Scene; 3] = [
    Scene {
        heading: Heading {
            name: "What's short",
            summary: "A deck should fill evenly. Kinds of card that lag behind move up, most of all when several cards are missing.",
        },
        steps: &[
            step(0, 1900),
            step(1900, 3800),
            step(3800, 6100),
            leaving(6100, 8400, 9800),
        ],
    },
    Scene {
        heading: Heading {
            name: "Today's swipes",
            summary: "Kinds you've been adding today move up and kinds you've been skipping move down, unless the deck is short on them.",
        },
        steps: &[
            step(9800, 13_000),
            step(13_000, 14_200),
            step(14_200, 15_400),
            leaving(15_400, 17_400, 18_400),
        ],
    },
    Scene {
        heading: Heading {
            name: "The next card",
            summary: "Each add changes what the deck needs, and so what comes next.",
        },
        steps: &[
            step(18_400, 21_200),
            step(21_200, 23_200),
            step(23_200, 25_400),
            step(25_400, 27_400),
        ],
    },
];

/// The line under the demo.
pub(crate) const NOTE: &str =
    "An example deck. Zwipe ranks cards in batches of 25, then shuffles each batch.";

/// The demo's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Zwipe {}

impl Zwipe {
    /// A step of a scene, each counted from 0.
    pub(crate) fn step(scene: usize, step: usize) -> Option<&'static Step> {
        SCENES.get(scene)?.steps.get(step)
    }
}

impl Script for Zwipe {
    /// The time on show picks the line.
    const PLACES_CODE: bool = true;
    const RESUMES: bool = true;

    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let step = Self::step(scene, step)?;
        let (code, line) = lit(step.rest.into())?;
        let moving = step.stretch.length();
        Some(Cue {
            code,
            line: Some(line),
            moving,
            // The picture plays straight on into the next step.
            reading: moving.saturating_sub(EASE),
        })
    }
}

/// The example deck's size and targets, which are Zwipe's own defaults for Commander.
pub(crate) static PROFILE: DeckProfile = DeckProfile {
    size: 100,
    targets: [
        (TargetKind::Lands, 37),
        (TargetKind::Ramp, 10),
        (TargetKind::Draw, 10),
        (TargetKind::Removal, 8),
        (TargetKind::Wipes, 3),
    ],
};

/// The cards in the deck as it starts.
const CARDS_HELD: i64 = 60;
/// The lands among them.
const LANDS_HELD: i64 = 23;
/// The cards of each role among them.
const ROLES_HELD: [(TargetRole, i64); 4] = [
    (TargetRole::Ramp, 2),
    (TargetRole::Draw, 10),
    (TargetRole::Removal, 9),
    (TargetRole::Wipe, 0),
];

/// Today's swipes as the deck starts, oldest first: the card's role and what became of it.
pub(crate) const SWIPES: [(TargetRole, SwipeOutcome); 20] = {
    use SwipeOutcome::{Added, Skipped};
    use TargetRole::{Draw, Ramp, Removal, Wipe};
    [
        (Draw, Added),
        (Removal, Skipped),
        (Draw, Added),
        (Ramp, Added),
        (Wipe, Skipped),
        (Draw, Added),
        (Removal, Skipped),
        (Removal, Skipped),
        (Draw, Added),
        (Draw, Skipped),
        (Ramp, Skipped),
        (Draw, Added),
        (Wipe, Skipped),
        (Removal, Skipped),
        (Draw, Added),
        (Ramp, Added),
        (Removal, Skipped),
        (Wipe, Skipped),
        (Draw, Added),
        (Removal, Skipped),
    ]
};

/// A card in the row.
#[derive(Debug, PartialEq)]
pub(crate) struct Card {
    /// Its name.
    pub name: &'static str,
    /// What it does for the deck.
    pub role: TargetRole,
    /// How well it suits the commander. Made up.
    pub fit: f64,
}

const fn card(name: &'static str, role: TargetRole, fit: f64) -> Card {
    Card { name, role, fit }
}

/// The cards up next, best fit first.
pub(crate) static CARDS: [Card; 8] = [
    card("Generous Gift", TargetRole::Removal, 0.34),
    card("Wrath of God", TargetRole::Wipe, 0.339),
    card("Rhystic Study", TargetRole::Draw, 0.33),
    card("Beast Within", TargetRole::Removal, 0.31),
    card("Harmonize", TargetRole::Draw, 0.286),
    card("Cultivate", TargetRole::Ramp, 0.285),
    card("Farewell", TargetRole::Wipe, 0.284),
    card("Arcane Signet", TargetRole::Ramp, 0.255),
];

/// Where the deck stands on one kind of card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Need {
    /// The kind.
    pub kind: TargetKind,
    /// How many the deck wants.
    pub target: u8,
    /// How many it holds.
    pub held: i64,
    /// The share of the target it is behind by, 0 to 1.
    pub short: f64,
    /// How hard that pulls, 0 to 1.
    pub pull: f64,
    /// How today's swipes lean, before a short kind is kept from leaning away.
    pub raw_lean: f64,
    /// How they lean once it is.
    pub lean: f64,
    /// What the pull and the lean add to a card's score.
    pub lift: f64,
}

/// What a card's place in the row is worked out from. The first scene brings in the pull alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ranking {
    /// How well it suits the commander.
    Fit,
    /// That and its kind's pull.
    Pull,
    /// That, the pull and the lean, as Zwipe has it.
    Lift,
}

/// A card in its place, with the score that put it there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ranked {
    /// The card.
    pub card: &'static Card,
    /// Its score.
    pub score: f64,
}

/// The deck at one point of the story.
#[derive(Debug)]
pub(crate) struct Deck {
    /// The cards added since the start, in order.
    pub added: Vec<&'static Card>,
    /// How many cards it holds.
    pub cards: i64,
    /// How full it is, 0 to 1, which is the share of each target it should hold by then.
    pub fullness: f64,
    /// Where it stands on each kind, in the order they are shown.
    pub needs: [Need; 5],
}

impl Deck {
    /// The deck once `added` have been swiped into it.
    fn after(added: Vec<&'static Card>) -> Self {
        let mut counts = BoardCounts {
            cards: CARDS_HELD,
            lands: LANDS_HELD,
            roles: HashMap::from(ROLES_HELD),
        };
        for card in &added {
            counts.cards = counts.cards.saturating_add(1);
            let held = counts.roles.entry(card.role).or_default();
            *held = held.saturating_add(1);
        }
        let swipes: Vec<DeckSwipe> = SWIPES
            .into_iter()
            .chain(added.iter().map(|card| (card.role, SwipeOutcome::Added)))
            .enumerate()
            .map(|(at, (role, outcome))| DeckSwipe {
                at,
                outcome,
                roles: vec![role],
            })
            .collect();

        let short = zwipe_pick::shortfalls(&PROFILE, &counts);
        let pulls = zwipe_pick::pulls(&PROFILE, &short);
        let raw_leans = zwipe_pick::leans(swipes.clone(), &Shortfalls::default());
        let leans = zwipe_pick::leans(swipes, &short);
        let needs = PROFILE.targets.map(|(kind, target)| {
            // Lands are counted apart from the roles, and no swipe leans toward them.
            let role = kind.role();
            let of = |gaps: &Shortfalls| {
                role.map_or(gaps.lands, |role| {
                    gaps.roles.get(&role).copied().unwrap_or_default()
                })
            };
            let lean_in = |leans: &BTreeMap<TargetRole, f64>| {
                role.and_then(|role| leans.get(&role).copied())
                    .unwrap_or_default()
            };
            let (pull, lean) = (of(&pulls), lean_in(&leans));
            Need {
                kind,
                target,
                held: role.map_or(counts.lands, |role| {
                    counts.roles.get(&role).copied().unwrap_or_default()
                }),
                short: of(&short),
                pull,
                raw_lean: lean_in(&raw_leans),
                lean,
                lift: zwipe_pick::lift(pull, lean),
            }
        });
        Self {
            added,
            cards: counts.cards,
            fullness: zwipe_pick::fullness(&PROFILE, &counts),
            needs,
        }
    }

    /// The deck once the first card of its row is swiped into it.
    fn add_first(&self) -> Self {
        let first = self.row(Ranking::Lift).first().map(|ranked| ranked.card);
        Self::after(self.added.iter().copied().chain(first).collect())
    }

    /// What a card's role adds to its score.
    pub(crate) fn lift(&self, role: TargetRole, by: Ranking) -> f64 {
        let need = self.needs.iter().find(|need| need.kind == role.into());
        need.map_or(0.0, |need| match by {
            Ranking::Fit => 0.0,
            Ranking::Pull => zwipe_pick::lift(need.pull, 0.0),
            Ranking::Lift => need.lift,
        })
    }

    /// The cards still in the row, highest score first.
    pub(crate) fn row(&self, by: Ranking) -> Vec<Ranked> {
        let score = |card: &Card| card.fit + self.lift(card.role, by);
        let mut row: Vec<Ranked> = CARDS
            .iter()
            .filter(|card| !self.added.contains(card))
            .map(|card| Ranked {
                card,
                score: score(card),
            })
            .collect();
        row.sort_by(|a, b| b.score.total_cmp(&a.score));
        row
    }
}

/// The deck as it starts, after the first card of its row is added, and after the next one is.
pub(crate) static DECKS: LazyLock<[Deck; 3]> = LazyLock::new(|| {
    let start = Deck::after(Vec::new());
    let second = start.add_first();
    let third = second.add_first();
    [start, second, third]
});

/// Which add, counted from 0, puts `card` in the deck; `None` if none does.
pub(crate) fn added(card: &Card) -> Option<usize> {
    let [.., last] = &*DECKS;
    last.added.iter().position(|added| *added == card)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::components::code_block;

    /// Each excerpt with the copy in `tests/zwipe` of the lines it quotes. The last is in two
    /// excerpts of `card/mod.rs`, which is too long to keep whole.
    const SOURCES: [(&Excerpt, &[&str]); 3] = [
        (&SHORT, &["role_lifts.rs.txt"]),
        (&LEAN, &["role_lifts.rs.txt"]),
        (&SCORE, &["card_weights.rs.txt", "card_push_score.rs.txt"]),
    ];

    /// Whether `quoted` is `source` with the same indent off every line.
    fn quotes(source: &[&str], quoted: &[&str]) -> bool {
        let Some(indent) = source[0].strip_suffix(quoted[0]) else {
            return false;
        };
        indent.trim().is_empty()
            && source
                .iter()
                .zip(quoted)
                .all(|(source, quoted)| source.strip_prefix(indent) == Some(*quoted))
    }

    /// Every run of lines between two gaps is in the copy as it is here, in this order. A blank line
    /// is a gap too. Doc comments and the blank lines of the copy don't count.
    #[test]
    fn every_line_on_show_is_in_the_source_it_quotes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/zwipe");
        for (excerpt, files) in SOURCES {
            let source: String = files
                .iter()
                .map(|file| std::fs::read_to_string(dir.join(file)).unwrap())
                .collect();
            let source: Vec<&str> = source
                .lines()
                .filter(|line| !line.is_empty() && !line.trim_start().starts_with("///"))
                .collect();
            let quoted: Vec<&str> = excerpt.code.lines().collect();
            let is_gap = |line: &&str| line.is_empty() || line.trim_start().starts_with("// ...");
            let mut from = 0;
            for run in quoted.split(is_gap) {
                if run.is_empty() {
                    continue;
                }
                let found = source[from..]
                    .windows(run.len())
                    .position(|lines| quotes(lines, run));
                let Some(found) = found else {
                    panic!("not in {files:?} in this order:\n{}", run.join("\n"));
                };
                from += found + run.len();
            }
        }
    }

    #[test]
    fn the_note_s_batch_is_zwipe_s() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/zwipe");
        let weights = std::fs::read_to_string(dir.join("card_weights.rs.txt")).unwrap();
        assert!(weights.contains("const BAND_SIZE: i64 = 25;"));
        assert!(NOTE.contains("batches of 25"));
    }

    #[test]
    fn the_lit_lines_are_the_mockup_s() {
        let lines = LIT.each_ref().map(|lit| {
            let (code, line) = super::lit(lit.from.into()).unwrap();
            assert_eq!(code, lit.code);
            line
        });
        assert_eq!(lines, [3, 10, 14, 15, 5, 7, 10, 12, 16, 6, 7, 6, 7]);
        assert!(LIT.is_sorted_by_key(|lit| lit.from));
    }

    #[test]
    fn each_step_starts_where_the_one_before_it_ended() {
        let mut at = 0;
        for (scene, step) in SCENES
            .iter()
            .enumerate()
            .flat_map(|(i, scene)| (0..scene.steps.len()).map(move |step| (i, step)))
        {
            assert!(Zwipe::scene(scene).is_some());
            let cue = Zwipe::cue(scene, step).unwrap();
            let step = Zwipe::step(scene, step).unwrap();
            assert_eq!(step.stretch.from, at);
            assert!(cue.moving > EASE, "{:?}", step.stretch);
            assert!(step.stretch.from < step.rest && step.rest <= step.stretch.to);
            at = step.stretch.to;
        }
        assert_eq!(at, 27_400);
        assert!(Zwipe::scene(SCENES.len()).is_none());
    }

    /// What the mockup's own sums give when they are run: held, short, pull, the lean before and
    /// after the short rule, and lift, by kind.
    #[expect(
        clippy::type_complexity,
        reason = "a table of numbers, read once by the test under it"
    )]
    const MOCKUP: [[(i64, f64, f64, f64, f64, f64); 5]; 3] = [
        [
            (23, 0.0, 0.0, 0.0, 0.0, 0.0),
            (2, 0.4, 0.177_777_777_778, 0.05, 0.05, 0.098_888_888_889),
            (
                10,
                0.0,
                0.0,
                0.188_888_888_889,
                0.188_888_888_889,
                0.037_777_777_778,
            ),
            (9, 0.0, 0.0, -0.16875, -0.16875, -0.03375),
            (0, 0.6, 0.054, -0.103_846_153_846, 0.0, 0.027),
        ],
        [
            (23, 0.0, 0.0, 0.0, 0.0, 0.0),
            (
                3,
                0.31,
                0.082_752_777_778,
                0.078_231_292_517,
                0.078_231_292_517,
                0.057_022_647_392,
            ),
            (
                10,
                0.0,
                0.0,
                0.177_248_677_249,
                0.177_248_677_249,
                0.035_449_735_45,
            ),
            (
                9,
                0.0,
                0.0,
                -0.178_571_428_571,
                -0.178_571_428_571,
                -0.035_714_285_714,
            ),
            (0, 0.61, 0.056_745_25, -0.109_890_109_89, 0.0, 0.028_372_625),
        ],
        [
            (23, 0.0, 0.0, 0.0, 0.0, 0.0),
            (
                3,
                0.32,
                0.091_022_222_222,
                0.071_428_571_429,
                0.071_428_571_429,
                0.059_796_825_397,
            ),
            (
                10,
                0.0,
                0.0,
                0.166_666_666_667,
                0.166_666_666_667,
                0.033_333_333_333,
            ),
            (9, 0.0, 0.0, -0.1875, -0.1875, -0.0375),
            (
                1,
                0.286_666_666_667,
                0.005_889_407_407,
                -0.071_428_571_429,
                0.0,
                0.002_944_703_704,
            ),
        ],
    ];

    #[test]
    fn the_numbers_are_the_mockup_s() {
        for ((deck, cards), wants) in DECKS.iter().zip([60, 61, 62]).zip(MOCKUP) {
            assert_eq!(deck.cards, cards);
            assert!(
                (deck.fullness - f64::from(i32::try_from(cards).unwrap()) / 100.0).abs() < 1e-9
            );
            for (need, want) in deck.needs.iter().zip(wants) {
                let (held, short, pull, raw_lean, lean, lift) = want;
                assert_eq!(need.held, held, "{need:?}");
                let pairs = [
                    (need.short, short),
                    (need.pull, pull),
                    (need.raw_lean, raw_lean),
                    (need.lean, lean),
                    (need.lift, lift),
                ];
                for (got, want) in pairs {
                    assert!(
                        (got - want).abs() < 1e-9,
                        "at {cards}: {need:?}, not {want}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_row_s_orders_are_the_mockup_s() {
        let [start, second, third] = &*DECKS;
        let rows = [
            start.row(Ranking::Fit),
            start.row(Ranking::Pull),
            start.row(Ranking::Lift),
            second.row(Ranking::Lift),
            third.row(Ranking::Lift),
        ];
        let rows = rows.map(|row| {
            let cards = row
                .iter()
                .map(|Ranked { card, score }| format!("{} {score:.4}", card.name));
            cards.collect::<Vec<_>>().join(", ")
        });
        let wants = [
            "Generous Gift 0.3400, Wrath of God 0.3390, Rhystic Study 0.3300, Beast Within 0.3100, Harmonize 0.2860, Cultivate 0.2850, Farewell 0.2840, Arcane Signet 0.2550",
            "Cultivate 0.3739, Wrath of God 0.3660, Arcane Signet 0.3439, Generous Gift 0.3400, Rhystic Study 0.3300, Farewell 0.3110, Beast Within 0.3100, Harmonize 0.2860",
            "Cultivate 0.3839, Rhystic Study 0.3678, Wrath of God 0.3660, Arcane Signet 0.3539, Harmonize 0.3238, Farewell 0.3110, Generous Gift 0.3063, Beast Within 0.2762",
            "Wrath of God 0.3674, Rhystic Study 0.3654, Harmonize 0.3214, Farewell 0.3124, Arcane Signet 0.3120, Generous Gift 0.3043, Beast Within 0.2743",
            "Rhystic Study 0.3633, Harmonize 0.3193, Arcane Signet 0.3148, Generous Gift 0.3025, Farewell 0.2869, Beast Within 0.2725",
        ];
        assert_eq!(rows, wants);
    }

    #[test]
    fn the_two_adds_are_the_ramp_card_and_the_wipe() {
        let added = DECKS[2].added.iter().map(|card| (card.name, card.role));
        assert_eq!(
            added.collect::<Vec<_>>(),
            [
                ("Cultivate", TargetRole::Ramp),
                ("Wrath of God", TargetRole::Wipe),
            ]
        );
    }

    #[test]
    fn the_deck_past_its_removal_target_never_pulls_it_and_a_short_kind_never_leans_away() {
        for need in DECKS.iter().flat_map(|deck| &deck.needs) {
            if need.held >= i64::from(need.target) {
                assert!(need.pull <= 0.0, "{need:?}");
            }
            if need.short > 0.0 {
                assert!(need.lean >= 0.0, "{need:?}");
            }
        }
        let over = |need: &Need| need.held > i64::from(need.target);
        assert!(DECKS[0].needs.iter().any(over));
        let kept = |need: &Need| need.short > 0.0 && need.raw_lean < 0.0;
        assert!(DECKS[0].needs.iter().any(kept));
    }

    #[test]
    fn every_excerpt_is_highlighted_line_for_line_and_fits() {
        let counts = SOURCES.map(|(excerpt, _)| excerpt.code.lines().count());
        assert_eq!(counts.into_iter().max(), Some(LINES));
        for (excerpt, _) in SOURCES {
            let html = code_block::highlighted(excerpt.code).unwrap();
            assert_eq!(html.split('\n').count(), excerpt.code.lines().count());
        }
    }
}
