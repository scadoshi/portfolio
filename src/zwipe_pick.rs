//! How Zwipe moves the kinds of card a deck needs up its swipe pile, as `zerver` has it in
//! `deck/role_lifts.rs`: what the deck is short on, how hard each gap pulls, and which way today's
//! swipes lean. The lines are Zwipe's but for the few that `EDITS`, in the tests, lists. A deck here
//! is a size and five targets, a role is an enum where Zwipe has a slug, and a swipe has a place in
//! the day where Zwipe has a time.

use std::collections::{BTreeMap, HashMap};

/// What a deck has a target for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetKind {
    /// Lands of any kind.
    Lands,
    /// Cards that make more mana.
    Ramp,
    /// Cards that draw more cards.
    Draw,
    /// Cards that deal with one thing.
    Removal,
    /// Cards that clear the board.
    Wipes,
}

/// The kinds that are card roles, which is every one but lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum TargetRole {
    /// Cards that make more mana.
    Ramp,
    /// Cards that draw more cards.
    Draw,
    /// Cards that deal with one thing.
    Removal,
    /// Cards that clear the board.
    Wipe,
}

impl TargetRole {
    /// Every role.
    const ALL: [Self; 4] = [Self::Ramp, Self::Draw, Self::Removal, Self::Wipe];
}

impl TargetKind {
    /// The role it is, or `None` for lands.
    pub(crate) fn role(self) -> Option<TargetRole> {
        TargetRole::ALL
            .into_iter()
            .find(|&role| self == role.into())
    }
}

impl From<TargetRole> for TargetKind {
    fn from(role: TargetRole) -> Self {
        match role {
            TargetRole::Ramp => Self::Ramp,
            TargetRole::Draw => Self::Draw,
            TargetRole::Removal => Self::Removal,
            TargetRole::Wipe => Self::Wipes,
        }
    }
}

/// The deck: the size it builds toward and how many of each kind it wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeckProfile {
    /// The cards in a full deck.
    pub size: u32,
    /// Each kind with its target.
    pub targets: [(TargetKind, u8); 5],
}

impl DeckProfile {
    /// How many of `kind` it wants.
    fn target(&self, kind: TargetKind) -> Option<u8> {
        let target = self.targets.iter().find(|(of, _)| *of == kind);
        target.map(|&(_, target)| target)
    }
}

/// How full a deck holding `counts` is, 0 to 1, by the first line of [`shortfalls`].
pub(crate) fn fullness(profile: &DeckProfile, counts: &BoardCounts) -> f64 {
    (count(counts.cards) / f64::from(profile.size.max(1))).min(1.0)
}

/// Weight of a kind's pull in a card's score, from Zwipe's `card/mod.rs`.
const W_SHORT: f64 = 0.5;

/// Weight of a kind's lean in a card's score, from Zwipe's `card/mod.rs`.
const W_LEAN: f64 = 0.2;

/// What a card with one role adds to its score, from how hard the role pulls and how it leans: the
/// sum Zwipe has Postgres do in `push_score`, where the pull is called `short`.
pub(crate) fn lift(short: f64, lean: f64) -> f64 {
    let floor = if short > 0.0 { 0.0 } else { -1.0 };
    W_SHORT * short + W_LEAN * lean.max(floor)
}

/// Swipes in a deck that count toward its leans, newest first. Only cards with a role count.
pub(crate) const SWIPE_WINDOW: usize = 50;

/// Swipes a role needs before its own add rate outweighs the window's.
const LEAN_SHRINK: f64 = 10.0;

/// Missing cards at which a gap pulls with its whole share. A target of 3 is far behind in share
/// when only 2 cards are missing, so a gap under this many pulls less.
const FULL_PULL_CARDS: f64 = 6.0;

/// What the main board holds, by copies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct BoardCounts {
    /// Every card on the main board.
    pub cards: i64,
    /// Lands of any kind.
    pub lands: i64,
    /// Copies per card role. A card with two roles counts under both.
    pub roles: HashMap<TargetRole, i64>,
}

/// Whether a swipe kept the card or passed on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SwipeOutcome {
    /// The card went on the main board.
    Added,
    /// The card was skipped.
    Skipped,
}

/// One add or skip in a deck.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeckSwipe {
    /// Its place among the day's swipes, the newest highest.
    pub at: usize,
    /// What it did.
    pub outcome: SwipeOutcome,
    /// The card's roles.
    pub roles: Vec<TargetRole>,
}

/// How far a deck is behind on each kind of card it has a target for, 0 to 1: the share missing
/// from [`shortfalls`], or how hard that gap pulls from [`pulls`]. A kind that is on pace is left
/// out.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Shortfalls {
    /// Behind on lands.
    pub lands: f64,
    /// Behind on a card role.
    pub roles: BTreeMap<TargetRole, f64>,
}

/// What `profile`'s deck is short on, holding `counts`.
///
/// Each target is paced by how full the deck is, so an empty deck is short on nothing and a deck
/// at 60 of 100 cards should hold 60% of each target.
#[must_use]
pub(crate) fn shortfalls(profile: &DeckProfile, counts: &BoardCounts) -> Shortfalls {
    let size = profile.size;
    let fullness = (count(counts.cards) / f64::from(size.max(1))).min(1.0);
    let short = |target: Option<i32>, held: i64| {
        target.map_or(0.0, |target| shortfall(target, held, fullness))
    };
    let roles = TargetRole::ALL
        .into_iter()
        .filter_map(|role| {
            let held = counts.roles.get(&role).copied().unwrap_or(0);
            let short = short(profile.target(role.into()).map(i32::from), held);
            (short > 0.0).then_some((role, short))
        })
        .collect();
    Shortfalls {
        lands: short(
            profile.target(TargetKind::Lands).map(i32::from),
            counts.lands,
        ),
        roles,
    }
}

/// The share of `target` missing from `held` for a deck `fullness` (0 to 1) of the way there: 0
/// at or over the pace, and 0 for a target of 0.
fn shortfall(target: i32, held: i64, fullness: f64) -> f64 {
    if target <= 0 {
        return 0.0;
    }
    let target = f64::from(target);
    ((target * fullness - count(held)) / target).clamp(0.0, 1.0)
}

/// How hard each gap in `short` pulls on the swipe pile, 0 to 1: the share missing, less when that
/// share is only a few cards. `profile` is the one `short` was measured from.
///
/// Every gap keeps some pull, so a kind in `short` is still in the result.
#[must_use]
pub(crate) fn pulls(profile: &DeckProfile, short: &Shortfalls) -> Shortfalls {
    let roles = TargetRole::ALL
        .into_iter()
        .filter_map(|role| {
            let share = short.roles.get(&role).copied()?;
            Some((
                role,
                pull(share, profile.target(role.into()).map(i32::from)),
            ))
        })
        .collect();
    Shortfalls {
        lands: pull(
            short.lands,
            profile.target(TargetKind::Lands).map(i32::from),
        ),
        roles,
    }
}

/// The pull of a gap of `share` of `target`: all of `share` from [`FULL_PULL_CARDS`] missing cards
/// up, and below that `share` times the square of how near the gap comes to that many.
fn pull(share: f64, target: Option<i32>) -> f64 {
    let missing = share * f64::from(target.unwrap_or(0));
    share * (missing / FULL_PULL_CARDS).clamp(0.0, 1.0).powi(2)
}

/// A card count as a float. Decks hold far fewer cards than `i32::MAX`, where it stops.
fn count(cards: i64) -> f64 {
    f64::from(i32::try_from(cards).unwrap_or(i32::MAX))
}

/// Which roles today's swipes in a deck lean toward (above 0) or away from (below 0).
///
/// Reads the last [`SWIPE_WINDOW`] of `swipes`, all of them today's.
/// A swipe on a card with no role, such as a basic land, is left out before anything is counted. A
/// role's add rate is compared with the rate across that window, so skipping most cards lowers
/// no role by itself, and it is pulled toward 0 until the role has been swiped a few times. A role
/// in `short` never leans away. A role with no lean is left out.
#[must_use]
pub(crate) fn leans(mut swipes: Vec<DeckSwipe>, short: &Shortfalls) -> BTreeMap<TargetRole, f64> {
    swipes.retain(|swipe| !swipe.roles.is_empty());
    swipes.sort_by_key(|swipe| std::cmp::Reverse(swipe.at));
    swipes.truncate(SWIPE_WINDOW);

    let mut all = Tally::default();
    let mut by_role: BTreeMap<TargetRole, Tally> = BTreeMap::new();
    for swipe in swipes {
        all.count(swipe.outcome);
        for role in swipe.roles {
            by_role.entry(role).or_default().count(swipe.outcome);
        }
    }
    if all.swipes <= 0.0 {
        return BTreeMap::new();
    }
    let usual = all.added / all.swipes;
    by_role
        .into_iter()
        .filter_map(|(role, tally)| {
            let lean = (tally.added - usual * tally.swipes) / (tally.swipes + LEAN_SHRINK);
            let lean = if short.roles.contains_key(&role) {
                lean.max(0.0)
            } else {
                lean
            };
            (lean != 0.0).then_some((role, lean))
        })
        .collect()
}

/// Swipes seen and how many of them were adds.
#[derive(Debug, Default)]
struct Tally {
    swipes: f64,
    added: f64,
}

impl Tally {
    fn count(&mut self, outcome: SwipeOutcome) {
        self.swipes += 1.0;
        if outcome == SwipeOutcome::Added {
            self.added += 1.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use super::*;

    /// `deck/role_lifts.rs`, kept whole, and its git blob id in Zwipe's repository at 443123c.
    const SOURCE: (&str, &str) = (
        "role_lifts.rs.txt",
        "054b842fdd773e82cd89ff6fb830a7f150f8b345",
    );

    /// Where the lines held to Zwipe's start, there and here.
    const START: &str = "/// Swipes in a deck that count toward its leans";

    /// What Zwipe has, with what this file has in its place. `pub` is `pub(crate)` here as well.
    const EDITS: [(&str, &str); 14] = [
        (
            "/// The size a deck builds toward when its format names none.
const DEFAULT_DECK_SIZE: u32 = 100;

",
            "",
        ),
        (
            "    /// Copies per card role slug. A card with two roles counts under both.
    pub roles: HashMap<String, i64>,
",
            "    /// Copies per card role. A card with two roles counts under both.
    pub roles: HashMap<TargetRole, i64>,
",
        ),
        (
            "    /// When it happened.
    pub at: DateTime<Utc>,
",
            "    /// Its place among the day's swipes, the newest highest.
    pub at: usize,
",
        ),
        (
            "    /// The card's role slugs.
    pub roles: Vec<String>,
",
            "    /// The card's roles.
    pub roles: Vec<TargetRole>,
",
        ),
        (
            "    /// Behind on a card role, by slug.
    pub roles: BTreeMap<String, f64>,
",
            "    /// Behind on a card role.
    pub roles: BTreeMap<TargetRole, f64>,
",
        ),
        (
            "impl Shortfalls {
    /// Whether the deck is on pace everywhere.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lands <= 0.0 && self.roles.is_empty()
    }
}

",
            "",
        ),
        (
            "    let size = profile
        .format
        .and_then(|format| format.min_cards())
        .unwrap_or(DEFAULT_DECK_SIZE);
",
            "    let size = profile.size;
",
        ),
        (
            "            let slug = role.card_role().to_string();
            let held = counts.roles.get(&slug).copied().unwrap_or(0);
",
            "            let held = counts.roles.get(&role).copied().unwrap_or(0);
",
        ),
        (
            "(short > 0.0).then_some((slug, short))",
            "(short > 0.0).then_some((role, short))",
        ),
        (
            "            let slug = role.card_role().to_string();
            let share = short.roles.get(&slug).copied()?;
            Some((
                slug,
",
            "            let share = short.roles.get(&role).copied()?;
            Some((
                role,
",
        ),
        (
            "lean toward (above 0) or away from (below 0), by slug.",
            "lean toward (above 0) or away from (below 0).",
        ),
        (
            "/// Reads the last [`SWIPE_WINDOW`] of `swipes` made on `now`'s date in `zone`, UTC without one.
",
            "/// Reads the last [`SWIPE_WINDOW`] of `swipes`, all of them today's.
",
        ),
        (
            "pub fn leans(
    mut swipes: Vec<DeckSwipe>,
    now: DateTime<Utc>,
    zone: Option<Tz>,
    short: &Shortfalls,
) -> BTreeMap<String, f64> {
    let zone = zone.unwrap_or(Tz::UTC);
    let today = local_days::local_day(now, zone);
    swipes
        .retain(|swipe| !swipe.roles.is_empty() && local_days::local_day(swipe.at, zone) == today);
",
            "pub fn leans(mut swipes: Vec<DeckSwipe>, short: &Shortfalls) -> BTreeMap<TargetRole, f64> {
    swipes.retain(|swipe| !swipe.roles.is_empty());
",
        ),
        (
            "let mut by_role: BTreeMap<String, Tally>",
            "let mut by_role: BTreeMap<TargetRole, Tally>",
        ),
    ];

    /// The lines of `source` from [`START`] to its tests.
    fn rules(source: &str) -> String {
        let lines = source
            .lines()
            .skip_while(|line| !line.starts_with(START))
            .take_while(|line| *line != "#[cfg(test)]");
        lines.collect::<Vec<_>>().join("\n").trim_end().to_owned()
    }

    fn copy(file: &str) -> String {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/zwipe");
        std::fs::read_to_string(dir.join(file)).unwrap()
    }

    #[test]
    fn the_rules_are_zwipe_s_but_for_the_edits() {
        let mut app = rules(&copy(SOURCE.0));
        for (theirs, ours) in EDITS {
            assert_eq!(app.matches(theirs).count(), 1, "{theirs}");
            app = app.replace(theirs, ours);
        }
        let app = app.replace("\npub ", "\npub(crate) ");
        let ours = rules(include_str!("zwipe_pick.rs"));
        for (ours, theirs) in ours.lines().zip(app.lines()) {
            assert_eq!(ours, theirs, "ours is on the left");
        }
        assert_eq!(ours.lines().count(), app.lines().count());
    }

    #[test]
    fn the_copy_is_the_file_zwipe_s_history_holds() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/zwipe");
        let output = Command::new("git")
            .args(["hash-object", "--no-filters"])
            .arg(dir.join(SOURCE.0))
            .output()
            .unwrap();
        let id = String::from_utf8(output.stdout).unwrap();
        assert_eq!(id.trim(), SOURCE.1);
    }

    /// `card/mod.rs` is too long to keep whole, so the copies are two excerpts of it, lines 130 to
    /// 175 and 1975 to 2025 of git blob ef3a7d9ba1fcdec35363eff38a82785d92ff5398, and no id holds them.
    #[test]
    fn the_weights_and_the_sum_are_zwipe_s() {
        let weights = copy("card_weights.rs.txt");
        for (name, weight) in [("W_SHORT", W_SHORT), ("W_LEAN", W_LEAN)] {
            let line = format!("const {name}: f64 = {weight:?};");
            assert!(weights.lines().any(|theirs| theirs == line), "{line}");
        }
        let score = copy("card_push_score.rs.txt");
        let sum = [
            r#"" + (SELECT {W_SHORT} * short \"#,
            r"+ {W_LEAN} * GREATEST(lean, CASE WHEN short > 0 THEN 0 ELSE -1 END) \",
        ];
        let lines: Vec<&str> = score.lines().map(str::trim).collect();
        assert!(lines.windows(2).any(|lines| lines == sum));
    }

    fn deck() -> DeckProfile {
        DeckProfile {
            size: 100,
            targets: [
                (TargetKind::Lands, 37),
                (TargetKind::Ramp, 10),
                (TargetKind::Draw, 10),
                (TargetKind::Removal, 8),
                (TargetKind::Wipes, 3),
            ],
        }
    }

    #[test]
    fn a_role_past_its_target_pulls_nothing() {
        for role in TargetRole::ALL {
            let target = i64::from(deck().target(role.into()).unwrap());
            for held in [target, target + 1, target + 20] {
                let counts = BoardCounts {
                    cards: 100,
                    lands: 38,
                    roles: HashMap::from([(role, held)]),
                };
                let short = shortfalls(&deck(), &counts);
                let pulls = pulls(&deck(), &short);
                assert!(!pulls.roles.contains_key(&role), "{role:?} at {held}");
                assert!(pulls.lands <= 0.0, "lands past their target");
            }
        }
    }

    #[test]
    fn a_short_role_never_leans_away() {
        let skip = |at| DeckSwipe {
            at,
            outcome: SwipeOutcome::Skipped,
            roles: vec![TargetRole::Wipe, TargetRole::Removal],
        };
        let mut swipes: Vec<DeckSwipe> = (0..10).map(skip).collect();
        swipes.push(DeckSwipe {
            at: 10,
            outcome: SwipeOutcome::Added,
            roles: vec![TargetRole::Ramp],
        });
        let short = Shortfalls {
            lands: 0.0,
            roles: BTreeMap::from([(TargetRole::Wipe, 0.2)]),
        };
        let leans = leans(swipes, &short);
        assert!(!leans.contains_key(&TargetRole::Wipe), "{leans:?}");
        assert!(leans[&TargetRole::Removal] < 0.0, "{leans:?}");
        assert!(leans[&TargetRole::Ramp] > 0.0, "{leans:?}");
        // Nor does the sum let a lean away through while the kind pulls.
        assert!((lift(0.2, -0.3) - 0.1).abs() < 1e-9);
        assert!((lift(0.0, -0.3) + 0.06).abs() < 1e-9);
    }
}
