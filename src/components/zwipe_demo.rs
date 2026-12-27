//! The Zwipe page's demo: a deck's targets filling up beside the cards up next, which change places
//! as the deck changes.

use std::f64::consts::PI;
use std::sync::LazyLock;

use dioxus::prelude::*;

use crate::components::demo_motion::{self, Motion, Stretch};
use crate::components::demo_player::{Panel, Place, Player};
use crate::zwipe_demo::{
    self, CARDS, Card, DECKS, Deck, LINES, NOTE, Need, PROFILE, Ranking, SWIPES, Zwipe,
};
use crate::zwipe_pick::{SwipeOutcome, TargetKind, TargetRole};

/// When each added card starts its flight into the deck, in seconds like every time here.
const ADDS: [f64; 2] = [19.3, 23.6];
/// How long the flight takes.
const FLIGHT: f64 = 1.5;
/// When the swipes' dots start to come in, and how long after the last each one does.
const DOTS: (f64, f64) = (10.2, 0.095);
/// The first turn of the row in which a card that moves up one place just slides. Before it, each
/// card that moves up lifts over the others.
const SLIDES_FROM: usize = 3;

/// `part` of the way from 0 to 1, slow at both ends.
fn ease(part: f64) -> f64 {
    let part = part.clamp(0.0, 1.0);
    if part < 0.5 {
        4.0 * part.powi(3)
    } else {
        2.0f64.mul_add(-part, 2.0).powi(3).mul_add(-0.5, 1.0)
    }
}

/// How far `time` is through `from` to `to`, eased.
fn span(time: f64, from: f64, to: f64) -> f64 {
    ease((time - from) / (to - from))
}

fn mix(from: f64, to: f64, part: f64) -> f64 {
    (to - from).mul_add(part, from)
}

/// A value of the deck on its way through the two adds, each `parts` of the way in.
fn across(value: impl Fn(&Deck) -> f64, parts: [f64; 2]) -> f64 {
    let [start, second, third] = &*DECKS;
    let [first, then] = parts;
    mix(mix(value(start), value(second), first), value(third), then)
}

fn count(cards: i64) -> f64 {
    f64::from(i32::try_from(cards).unwrap_or(i32::MAX))
}

/// How much of each added card is in the deck's bars and counts.
fn landed(time: f64) -> [f64; 2] {
    ADDS.map(|add| span(time, add + 1.1, add + 1.9))
}

/// The row changing its order, or the order it starts in.
struct Turn {
    from: f64,
    to: f64,
    /// Each card's place, in the order of [`CARDS`]; `None` once it is in the deck.
    places: [Option<u8>; CARDS.len()],
    /// What its kind adds to each card's score.
    lifts: [f64; CARDS.len()],
}

/// Every order the row takes, worked out from the deck.
static TURNS: LazyLock<[Turn; 5]> = LazyLock::new(|| {
    let [start, second, third] = &*DECKS;
    [
        (0.0, 0.0, start, Ranking::Fit),
        (6.6, 7.9, start, Ranking::Pull),
        (15.9, 17.2, start, Ranking::Lift),
        (21.7, 22.9, second, Ranking::Lift),
        (25.9, 27.0, third, Ranking::Lift),
    ]
    .map(|(from, to, deck, ranking)| {
        let row = deck.row(ranking);
        let place = |card: &Card| {
            let place = row.iter().position(|ranked| ranked.card == card)?;
            u8::try_from(place).ok()
        };
        Turn {
            from,
            to,
            places: CARDS.each_ref().map(place),
            lifts: CARDS.each_ref().map(|card| deck.lift(card.role, ranking)),
        }
    })
});

/// A column of numbers beside the bars.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Column {
    Short,
    Pull,
    Lean,
    Lift,
}

impl Column {
    const ALL: [Self; 4] = [Self::Short, Self::Pull, Self::Lean, Self::Lift];

    /// How much of it shows.
    fn strength(self, time: f64) -> f64 {
        let (from, to) = match self {
            Self::Short => (2.7, 5.6),
            Self::Pull => (5.8, 9.8),
            Self::Lean => (13.2, 18.2),
            Self::Lift => (18.7, f64::INFINITY),
        };
        part(time, from, 0.3) * (1.0 - part(time, to, 0.2))
    }

    /// Its number for the kind that `need` picks out of a deck.
    fn value(self, time: f64, need: impl Fn(&Deck) -> Need) -> f64 {
        match self {
            Self::Short => across(|deck| need(deck).short, [0.0; 2]) * span(time, 2.7, 3.6),
            Self::Pull => across(|deck| need(deck).pull, [0.0; 2]),
            Self::Lean => {
                let kept = span(time, 14.5, 15.3);
                let lean = |deck: &Deck| mix(need(deck).raw_lean, need(deck).lean, kept);
                across(lean, [0.0; 2])
            }
            Self::Lift => across(
                |deck| need(deck).lift,
                [span(time, 21.0, 21.8), span(time, 25.2, 26.0)],
            ),
        }
    }

    /// The number as the page has it. What a kind adds to a score has its sign.
    fn text(self, value: f64) -> String {
        match self {
            Self::Short | Self::Pull if value < 0.005 => String::new(),
            Self::Short | Self::Pull => format!("{value:.2}"),
            Self::Lean | Self::Lift => signed(value),
        }
    }
}

/// How far `time` is through what starts at `from` and `lasts` so long, at an even pace.
fn part(time: f64, from: f64, lasts: f64) -> f64 {
    ((time - from) / lasts).clamp(0.0, 1.0)
}

/// A number with its sign; nothing at zero.
fn signed(value: f64) -> String {
    if value.abs() < 0.005 {
        String::new()
    } else {
        let sign = if value > 0.0 { '+' } else { '\u{2212}' };
        format!("{sign}{:.2}", value.abs())
    }
}

const fn kind_name(kind: TargetKind) -> &'static str {
    match kind {
        TargetKind::Lands => "Lands",
        TargetKind::Ramp => "Ramp",
        TargetKind::Draw => "Draw",
        TargetKind::Removal => "Removal",
        TargetKind::Wipes => "Wipes",
    }
}

const fn role_name(role: TargetRole) -> &'static str {
    match role {
        TargetRole::Ramp => "Ramp",
        TargetRole::Draw => "Draw",
        TargetRole::Removal => "Removal",
        TargetRole::Wipe => "Wipe",
    }
}

/// A count of cards and what follows it. Between two counts, one fades into the next.
#[component]
fn Count(value: f64, children: Element) -> Element {
    let part = value.fract();
    let whole = value.floor();
    rsx! {
        span { style: "opacity: {1.0 - part:.3}",
            "{whole:.0}"
            {children.clone()}
        }
        if part > 0.0 {
            span { style: "opacity: {part:.3}",
                "{whole + 1.0:.0}"
                {children}
            }
        }
    }
}

/// How many of a kind the deck holds at `time`.
fn held(index: usize, time: f64) -> f64 {
    across(
        |deck| deck.needs.get(index).map_or(0.0, |need| count(need.held)),
        landed(time),
    )
}

/// One kind of card: how many the deck holds of how many it wants, and the numbers that come of it.
#[component]
fn Row(index: usize, start: Need, time: f64) -> Element {
    let Need { kind, target, .. } = start;
    let goal = f64::from(target);
    let held = held(index, time);
    let full = (held / goal).min(1.0);
    let short = (across(|deck| deck.fullness, landed(time)) - full).max(0.0);
    let fill = if held.round() > goal {
        "zwipe-fill zwipe-over"
    } else if held.round() < goal {
        "zwipe-fill"
    } else {
        "zwipe-fill zwipe-met"
    };
    let gap = if short > 0.0 {
        span(time, 2.6, 3.5)
    } else {
        0.0
    };
    let swipes = (0u8..)
        .zip(SWIPES)
        .filter(|(_, (role, _))| kind.role() == Some(*role));
    let dots = swipes.map(|(at, (_, outcome))| {
        let (from, every) = DOTS;
        let from = f64::from(at).mul_add(every, from);
        let class = match outcome {
            SwipeOutcome::Added => "zwipe-dot",
            SwipeOutcome::Skipped => "zwipe-dot zwipe-skipped",
        };
        (class, span(time, from, from + 0.4))
    });
    rsx! {
        div { class: "zwipe-row", style: "--row: {index}",
            span { "{kind_name(kind)}" }
            div { class: "zwipe-track",
                // The gap runs on under the bar's round end, which leaves no notch between them.
                i {
                    class: "zwipe-gap",
                    class: if held > 0.0 { "zwipe-under" },
                    style: "--full: {full:.4}; --short: {short * gap:.4}; opacity: {gap:.3}",
                }
                i { class: "{fill}", style: "width: {full * 100.0:.2}%" }
            }
            div { class: "zwipe-pace" }
            for (i, (class, shown)) in dots.enumerate() {
                i { key: "{i}", class, style: "--dot: {i}; --in: {shown:.3}" }
            }
            div { class: "zwipe-count",
                Count { value: held,
                    small { "/{target}" }
                }
            }
            for column in Column::ALL {
                div {
                    class: "zwipe-value",
                    style: "opacity: {column.strength(time):.3}",
                    {column.text(column.value(time, |deck| deck.needs.get(index).copied().unwrap_or(start)))}
                }
            }
        }
    }
}

/// Where a card of the row is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Seat {
    /// Its place in the row, from 0, and between two while it changes them.
    at: f64,
    /// How far it is lifted over the ones it passes, from 0 to 1.
    raised: f64,
    /// How far it is swiped to the right, and then on its way into its kind's bar.
    swiped: f64,
    gone: f64,
    layer: i16,
}

/// The seat of the card at `index` of [`CARDS`], which `flight` of its way into the deck is over.
fn seat(index: usize, flight: f64, time: f64) -> Option<Seat> {
    let turn = TURNS.iter().rposition(|turn| time >= turn.from)?;
    let now = TURNS.get(turn)?;
    let before = TURNS.get(turn.saturating_sub(1))?;
    let part = if turn > 0 {
        span(time, now.from, now.to)
    } else {
        1.0
    };
    let to = *now.places.get(index)?;
    let from = *before.places.get(index)?;
    let place = f64::from(to.unwrap_or_default());
    let at = from.map_or(place, |from| mix(f64::from(from), place, part));
    let at = if to.is_some() { at } else { 0.0 };
    let climbs = match (from, to) {
        (Some(from), Some(to)) => from.saturating_sub(to),
        _ => 0,
    };
    let is_raised = climbs > 1 || (climbs == 1 && turn < SLIDES_FROM);
    let layer = i16::from(to.unwrap_or_default());
    let layer = match (flight > 0.0, is_raised) {
        (true, _) => 50,
        (false, true) => 30_i16.saturating_sub(layer),
        (false, false) => 10_i16.saturating_sub(layer),
    };
    Some(Seat {
        at,
        raised: if is_raised { (PI * part).sin() } else { 0.0 },
        swiped: ease(flight / 0.5),
        gone: ease((flight - 0.42) / 0.58),
        layer,
    })
}

/// What a card's kind adds to its score at `time`. It changes a moment before the row does.
fn lift(index: usize, time: f64) -> f64 {
    TURNS.iter().fold(0.0, |lift, turn| {
        let to = turn.lifts.get(index).copied().unwrap_or_default();
        mix(lift, to, span(time, turn.from - 0.7, turn.from))
    })
}

/// A card up next, or on its way into the deck.
#[component]
fn NextCard(index: usize, card: &'static Card, time: f64) -> Element {
    let flight = zwipe_demo::added(card)
        .and_then(|add| ADDS.get(add))
        .map_or(0.0, |&add| part(time, add, FLIGHT));
    let Some(seat) = seat(index, flight, time) else {
        return rsx! {};
    };
    let Seat {
        at,
        raised,
        swiped,
        gone,
        layer,
    } = seat;
    let needs = &PROFILE.targets;
    let row = needs
        .iter()
        .position(|&(kind, _)| kind == card.role.into())
        .unwrap_or_default();
    let goal = needs.get(row).map_or(1.0, |&(_, goal)| f64::from(goal));
    let full = (held(row, time) / goal).min(1.0);
    let left = 1.0 - part(gone, 0.93, 0.07);
    let lift = lift(index, time);
    let shown = part(lift.abs(), 0.004, 0.004);
    rsx! {
        div {
            class: "zwipe-card",
            style: "--at: {at:.4}; --raised: {raised:.4}; --swiped: {swiped:.4}; --gone: {gone:.4}; --left: {left:.3}; --row: {row}; --full: {full:.4}; z-index: {layer}",
            b { "{card.name}" }
            span { "{role_name(card.role)}" }
            em { style: "opacity: {shown:.3}", "{signed(lift)}" }
        }
    }
}

/// The deck and the row of cards at `time`, in seconds.
#[component]
fn Picture(time: f64) -> Element {
    let [start, ..] = &*DECKS;
    let landed = landed(time);
    let fullness = across(|deck| deck.fullness, landed);
    let pace = span(time, 0.9, 1.7);
    // The bars give way to the swipes, and come back for the adds.
    let bars = 1.0 - span(time, 9.7, 10.2) + span(time, 18.3, 18.9);
    rsx! {
        div {
            class: "zwipe-draw",
            style: "--fullness: {fullness:.4}; --pace: {pace:.3}; --bars: {bars:.3}",
            div { class: "zwipe-small zwipe-deck",
                Count { value: across(|deck| count(deck.cards), landed), " of {PROFILE.size} cards" }
            }
            div { class: "zwipe-small zwipe-keys",
                span {
                    i { class: "zwipe-dot" }
                    "Added"
                }
                span {
                    i { class: "zwipe-dot zwipe-skipped" }
                    "Skipped"
                }
            }
            for column in Column::ALL {
                div {
                    class: "zwipe-small zwipe-column",
                    style: "opacity: {column.strength(time):.3}",
                    "{column:?}"
                }
            }
            for (index, start) in start.needs.into_iter().enumerate() {
                Row { key: "{index}", index, start, time }
            }
            div { class: "zwipe-small zwipe-next", "Up next" }
            for (index, card) in CARDS.iter().enumerate() {
                NextCard { key: "{index}", index, card, time }
            }
        }
    }
}

/// The stretch a step plays. A step by hand stops at the step's `rest`, where play goes on until the
/// picture has made way for the next scene. A pause leaves it as it was.
fn use_stretch(place: Place<Zwipe>, visit: u32) -> Option<Stretch> {
    let motion = use_context::<Motion>();
    let mut last = use_hook(|| CopyValue::new(None::<(Place<Zwipe>, u32, Stretch)>));
    let known = *last.peek();
    if let Some((_, _, stretch)) = known.filter(|&(at, on, _)| (at, on) == (place, visit)) {
        return Some(stretch);
    }
    let step = Zwipe::step(place.scene, place.step)?;
    let plays_on = *motion.playing.peek() && !demo_motion::is_reduced();
    let to = if plays_on { step.stretch.to } else { step.rest };
    let stretch = Stretch { to, ..step.stretch };
    last.set(Some((place, visit, stretch)));
    Some(stretch)
}

/// The deck, the row and the code behind them, at a place.
#[component]
fn Stage(place: Place<Zwipe>, visit: u32) -> Element {
    let Some(stretch) = use_stretch(place, visit) else {
        return rsx! {};
    };
    let pictures = demo_motion::use_timeline(stretch, visit);
    // The code goes by the picture on its way in.
    let time = pictures
        .last()
        .map_or_else(|| stretch.to.into(), |last| last.value.time * 1000.0);
    let Some((code, line)) = zwipe_demo::lit(time) else {
        return rsx! {};
    };
    rsx! {
        Panel { code, line: Some(line), lines: LINES, tall: None }
        div { class: "demo-state zwipe-demo",
            div {
                class: "zwipe-view",
                role: "img",
                aria_label: "A deck's card targets and the next cards, reordering as the deck changes",
                div { class: "demo-pictures", aria_hidden: "true",
                    for layer in pictures {
                        div {
                            key: "{layer.id}",
                            class: layer.class(),
                            style: layer.value.style(),
                            Picture { time: layer.value.time }
                        }
                    }
                }
            }
        }
    }
}

/// How Zwipe picks the next cards: by what the deck is short on and what today's swipes lean toward.
#[component]
pub(crate) fn ZwipeDemo() -> Element {
    let state = use_callback(move |(place, visit): (Place<Zwipe>, u32)| {
        rsx! {
            Stage { place, visit }
        }
    });
    rsx! {
        Player::<Zwipe> { title: "How Zwipe picks the next card", state,
            p { class: "demo-note", "{NOTE}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::demo_player;

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<Zwipe>();
    }

    #[test]
    fn a_card_that_is_added_flies_from_the_front_of_the_row() {
        for (add, starts) in ADDS.into_iter().enumerate() {
            let index = CARDS
                .iter()
                .position(|card| zwipe_demo::added(card) == Some(add))
                .unwrap();
            let seat = seat(index, 0.0, starts).unwrap();
            assert!(seat.at.abs() < 1e-9, "{seat:?}");
        }
    }

    #[test]
    fn every_place_of_the_row_is_taken_once_at_rest() {
        for turn in TURNS.iter() {
            let mut places: Vec<u8> = turn.places.into_iter().flatten().collect();
            places.sort_unstable();
            assert!(places.iter().copied().eq((0u8..).take(places.len())));
        }
    }

    #[test]
    fn a_count_fades_between_whole_cards_only_while_a_card_lands() {
        assert!(held(1, 19.0).fract().abs() < 1e-9);
        assert!(held(1, 20.8).fract() > 0.0);
        assert!((held(1, 22.0) - 3.0).abs() < 1e-9);
    }

    #[test]
    fn the_swipes_dots_are_all_in_before_the_lean_shows() {
        let (from, every) = DOTS;
        let last = f64::from(u8::try_from(SWIPES.len()).unwrap()).mul_add(every, from);
        assert!(last + 0.4 < 13.2);
    }
}
