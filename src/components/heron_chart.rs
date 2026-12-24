//! What the Heron demo's chart draws at a moment of its timeline: Heron's memory over six days,
//! during one count, and during one after the fix. Times are in seconds, memory is in MB, and an
//! `x` runs from 0 at the chart's left edge to 1 at its right.
//!
//! The figures are the ones in Heron's notes for 2026-10-07. The shape of each line between them,
//! and when in a day each kill came, are drawn by hand.

use std::iter;

/// The limit Heron was killed at.
pub(crate) const LIMIT: f64 = 128.0;
/// The limit after the fix.
const NEW_LIMIT: f64 = 256.0;
/// What the chart's top stands for, before and after the limit goes up.
const TOP: f64 = 150.0;
const NEW_TOP: f64 = 300.0;
/// What Heron idles at since the fix.
const IDLE: f64 = 20.0;
/// The most the first large count after the fix came to, the page cache with it.
pub(crate) const PEAK: f64 = 96.0;
/// How long Heron is gone after a kill, in days. Five seconds would be too thin to see.
const GAP: f64 = 0.04;
/// How many checks a day has on the chart. The real ones are five minutes apart.
const CHECKS_A_DAY: f64 = 6.0;
/// How many checks the chart has.
const CHECKS: u32 = 36;
/// The one check that came while Heron was gone.
const LATE: u32 = 33;
/// How many straight pieces draw a curve.
const PIECES: u32 = 60;

/// The kills: the check each one comes after, and by how much of a day. The last comes just before
/// its check instead.
const KILLS: [(u32, f64); 15] = [
    (1, 0.095),
    (3, 0.06),
    (5, 0.08),
    (7, 0.05),
    (10, 0.1),
    (12, 0.07),
    (14, 0.095),
    (17, 0.06),
    (19, 0.08),
    (21, 0.05),
    (23, 0.1),
    (25, 0.07),
    (28, 0.095),
    (30, 0.06),
    (LATE, -0.018),
];

/// A point of a curve: where, and how high.
pub(crate) type Point = (f64, f64);

pub(crate) fn lerp(from: f64, to: f64, part: f64) -> f64 {
    (to - from).mul_add(part, from)
}

/// `part` of the way, starting and stopping gently.
pub(crate) fn soft(part: f64) -> f64 {
    let part = part.clamp(0.0, 1.0);
    part * part * 2.0f64.mul_add(-part, 3.0)
}

/// How far `time` is from `from` to `to`, starting and stopping more gently than [`soft`].
pub(crate) fn span(time: f64, from: f64, to: f64) -> f64 {
    let part = ((time - from) / (to - from)).clamp(0.0, 1.0);
    if part < 0.5 {
        4.0 * part.powi(3)
    } else {
        2.0f64.mul_add(-part, 2.0).powi(3).mul_add(-0.5, 1.0)
    }
}

/// How a [`Key`]'s value is reached from the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Soft,
    Straight,
}

/// A value at a time, and the way to it.
type Key = (f64, f64, Way);

/// The value at `time` on the way through `keys`.
fn track(time: f64, keys: impl IntoIterator<Item = Key>) -> f64 {
    let mut last: Option<Key> = None;
    for key in keys {
        let (at, value, way) = key;
        if time <= at {
            let Some((from, start, _)) = last else {
                return value;
            };
            let part = (time - from) / (at - from);
            let part = match way {
                Way::Soft => soft(part),
                Way::Straight => part,
            };
            return lerp(start, value, part);
        }
        last = Some(key);
    }
    last.map_or(0.0, |(_, value, _)| value)
}

/// Points of `curve` from `from` to `to`.
pub(crate) fn points(from: f64, to: f64, curve: impl Fn(f64) -> f64) -> Vec<Point> {
    (0..=PIECES)
        .map(|i| lerp(from, to, f64::from(i) / f64::from(PIECES)))
        .map(|x| (x, curve(x)))
        .collect()
}

/// When the check numbered `index` comes, in days.
fn check_day(index: u32) -> f64 {
    (f64::from(index) + 0.5) / CHECKS_A_DAY
}

/// `UptimeRobot`'s checks: the day of each, and whether it timed out.
pub(crate) fn checks() -> impl Iterator<Item = (f64, bool)> {
    (0..CHECKS).map(|index| (check_day(index), index == LATE))
}

/// The stretch between two kills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Life {
    /// When it starts and ends, in days.
    pub from: f64,
    pub to: f64,
    /// Whether it ends in a kill. The last one runs off the chart.
    pub is_killed: bool,
    /// Bends its curve so no two in a row look alike.
    bend: f64,
}

impl Life {
    /// Heron's memory on `day`: up from nothing, idling between 66 and 100, then the climb to the
    /// limit if it is killed.
    pub(crate) fn memory(&self, day: f64) -> f64 {
        const IDLING: [(f64, f64); 8] = [
            (0.0, 0.0),
            (0.1, 66.0),
            (0.3, 70.0),
            (0.4, 92.0),
            (0.5, 78.0),
            (0.62, 76.0),
            (0.72, 97.0),
            (0.78, 90.0),
        ];
        let end = if self.is_killed {
            [(0.86, 92.0), (1.0, LIMIT)]
        } else {
            [(0.86, 87.0), (1.0, 84.0)]
        };
        let part = ((day - self.from) / (self.to - self.from)).clamp(0.0, 1.0);
        let keys = IDLING.into_iter().chain(end);
        track(
            part.powf(self.bend),
            keys.map(|(at, value)| (at, value, Way::Soft)),
        )
    }
}

/// When each kill came, in days.
fn kills() -> impl Iterator<Item = f64> {
    KILLS
        .into_iter()
        .map(|(check, after)| check_day(check) + after)
}

/// The first kill and the last, which the chart shows from up close.
pub(crate) fn close_ups() -> impl Iterator<Item = f64> {
    kills().take(1).chain(kills().last())
}

/// Every stretch between kills over the six days.
pub(crate) fn lives() -> impl Iterator<Item = Life> {
    let starts = iter::once(-0.55).chain(kills().map(|kill| kill + GAP));
    let ends = kills()
        .map(|kill| (kill, true))
        .chain(iter::once((6.4, false)));
    let bends = [1.0, 1.25, 0.85, 1.1, 0.75].into_iter().cycle();
    starts
        .zip(ends)
        .zip(bends)
        .map(|((from, (to, is_killed)), bend)| Life {
            from,
            to,
            is_killed,
            bend,
        })
}

/// How much of the gap after a kill on day `kill` is over, from 0 to 1.
pub(crate) fn gone(kill: f64, day: f64) -> f64 {
    ((day - kill) / GAP).clamp(0.0, 1.0)
}

/// The day the gap after a kill on day `kill` has come to by `day`.
pub(crate) fn gap_end(kill: f64, day: f64) -> f64 {
    day.min(kill + GAP)
}

/// The day the first scene has come to.
pub(crate) fn day(time: f64) -> f64 {
    let first = kills().next().unwrap_or_default();
    let last = kills().last().unwrap_or_default();
    track(
        time,
        [
            (0.0, 0.1, Way::Soft),
            (2.0, first, Way::Straight),
            (3.6, first + GAP, Way::Straight),
            (4.6, 0.5, Way::Straight),
            (11.0, 5.46, Way::Soft),
            (12.6, last, Way::Straight),
            (14.2, last + GAP, Way::Straight),
            (15.4, 5.79, Way::Soft),
            (18.0, 6.0, Way::Soft),
        ],
    )
}

/// The days at the chart's left and right edges in the first scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Window {
    pub from: f64,
    pub to: f64,
}

impl Window {
    /// Close on the first kill, then all six days, then close on the last, then all six again.
    pub(crate) fn at(time: f64) -> Self {
        let edge = |wide: f64, near: f64, first: f64| {
            track(
                time,
                [
                    (4.4, first, Way::Soft),
                    (5.8, wide, Way::Soft),
                    (10.9, wide, Way::Soft),
                    (12.2, near, Way::Soft),
                    (15.2, near, Way::Soft),
                    (16.8, wide, Way::Soft),
                ],
            )
        };
        Self {
            from: edge(0.0, 5.32, 0.0),
            to: edge(6.0, 5.9, 0.6),
        }
    }

    /// Where `day` is.
    pub(crate) fn x(self, day: f64) -> f64 {
        (day - self.from) / (self.to - self.from)
    }

    /// How close it is, from 0 for all six days to 1.
    pub(crate) fn closeness(self) -> f64 {
        ((1.6 - (self.to - self.from)) / 0.9).clamp(0.0, 1.0)
    }
}

/// What fills Heron's memory during a count before the fix, from the bottom up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Band {
    /// What glibc's malloc kept of what was freed.
    Kept,
    /// The tarball.
    Tarball,
    /// `to_vec`'s copy of it.
    Copy,
    /// The files unpacked in `/tmp`.
    Files,
}

impl Band {
    pub(crate) const ALL: [Self; 4] = [Self::Kept, Self::Tarball, Self::Copy, Self::Files];

    /// Where it starts to grow.
    pub(crate) fn from(self) -> f64 {
        match self {
            Self::Kept => 0.0,
            Self::Tarball => 0.3,
            Self::Copy => 0.44,
            Self::Files => 0.56,
        }
    }

    /// How much it holds at `x`.
    fn holds(self, x: f64) -> f64 {
        /// Zwipe's tarball.
        const TARBALL: f64 = 24.0;
        match self {
            Self::Kept => 66.0,
            Self::Tarball | Self::Copy => TARBALL * soft((x - self.from()) / 0.05),
            // The files take what is left, quickly at first.
            Self::Files => {
                let part = ((x - self.from()) / (KILLED_AT - self.from())).clamp(0.0, 1.0);
                (LIMIT - 66.0 - 2.0 * TARBALL) * (1.0 - (1.0 - part).powi(6))
            }
        }
    }

    /// Its top edge at `x`, on the bands below it.
    pub(crate) fn top(self, x: f64) -> f64 {
        let below = Self::ALL.into_iter().take_while(|band| *band != self);
        below.map(|band| band.holds(x)).sum::<f64>() + self.holds(x)
    }

    /// Its bottom edge at `x`.
    pub(crate) fn bottom(self, x: f64) -> f64 {
        self.top(x) - self.holds(x)
    }
}

/// Where the count before the fix meets the limit.
pub(crate) const KILLED_AT: f64 = 0.84;

/// How far the count before the fix has come.
pub(crate) fn count_before(time: f64) -> f64 {
    track(
        time,
        [
            (18.4, 0.0, Way::Soft),
            (20.2, 0.3, Way::Soft),
            (22.7, 0.44, Way::Soft),
            (25.2, 0.56, Way::Soft),
            (27.4, KILLED_AT, Way::Soft),
            (28.6, 0.97, Way::Soft),
            (31.4, 1.0, Way::Soft),
        ],
    )
}

/// What a count after the fix writes to disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Write {
    Tarball,
    Files,
}

impl Write {
    pub(crate) const ALL: [Self; 2] = [Self::Tarball, Self::Files];

    /// Where it starts and ends.
    pub(crate) fn range(self) -> Point {
        match self {
            Self::Tarball => (0.2, 0.57),
            Self::Files => (0.6, 0.87),
        }
    }

    /// Where each of the chunks drawn falling to the disk sets off.
    pub(crate) fn chunks(self) -> impl Iterator<Item = f64> {
        let count = match self {
            Self::Tarball => 16,
            Self::Files => 13,
        };
        let (from, to) = self.range();
        (0..count).map(move |i| lerp(from, to, (f64::from(i) + 0.5) / f64::from(count)))
    }

    /// How much of it is written at `x`, from 0 to 1.
    fn written(self, x: f64) -> f64 {
        let (from, to) = self.range();
        ((x - from) / (to - from)).clamp(0.0, 1.0)
    }
}

/// How far the count after the fix has come.
pub(crate) fn count_after(time: f64) -> f64 {
    track(
        time,
        [
            (32.4, 0.0, Way::Soft),
            (34.6, 0.16, Way::Soft),
            (39.4, 0.59, Way::Soft),
            (42.6, 0.88, Way::Soft),
            (45.0, 1.0, Way::Soft),
        ],
    )
}

/// Heron's own memory at `x` of the count after the fix. It sinks as the new allocator comes in.
pub(crate) fn own_memory(time: f64, x: f64) -> f64 {
    let level = lerp(66.0, IDLE, span(time, 33.0, 34.4));
    let busy = soft((x - 0.2) / 0.04) * (1.0 - soft((x - 0.87) / 0.04));
    let ripple = 1.1f64.mul_add((x * 60.0).sin(), 0.8 * (x * 143.0).sin());
    ripple.mul_add(busy, level)
}

/// Heron's memory and the page cache together at `x` of the count after the fix. The cache grows
/// with what is written, and goes when the files are deleted.
pub(crate) fn with_cache(time: f64, x: f64) -> f64 {
    /// The portfolio's tarball. The files have the rest of the way to the peak.
    const TARBALL: f64 = 36.0;
    let written = TARBALL.mul_add(
        Write::Tarball.written(x),
        (PEAK - IDLE - TARBALL) * Write::Files.written(x),
    );
    let kept = 1.0 - soft((x - 0.89) / 0.05);
    let own = own_memory(time, x);
    // The ripple is Heron's, so it fades from the sum as the cache fills.
    let smooth = (written / 10.0).min(1.0) * kept;
    lerp(own, IDLE, smooth) + written * kept
}

/// The chart's scale: the limit, and the memory its top stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scale {
    pub limit: f64,
    top: f64,
}

impl Scale {
    /// The limit goes up at the end, and the chart with it.
    pub(crate) fn at(time: f64) -> Self {
        let up = span(time, 43.0, 44.4);
        Self {
            limit: lerp(LIMIT, NEW_LIMIT, up),
            top: lerp(TOP, NEW_TOP, up),
        }
    }

    /// Where `memory` is, from 0 at the chart's top to 1 at its bottom.
    pub(crate) fn y(self, memory: f64) -> f64 {
        1.0 - memory / self.top
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heron_is_gone_for_one_check_only() {
        for (day, is_late) in checks() {
            let is_up = lives().any(|life| (life.from..life.to).contains(&day));
            assert_eq!(is_up, !is_late, "the check on day {day}");
        }
    }

    #[test]
    fn heron_is_killed_at_the_limit_and_every_day() {
        let killed: Vec<Life> = lives().filter(|life| life.is_killed).collect();
        assert_eq!(killed.len(), KILLS.len());
        for life in &killed {
            assert!(life.from < life.to, "{life:?}");
            assert!((life.memory(life.to) - LIMIT).abs() < 1e-9, "{life:?}");
            let highest = points(life.from, life.to, |day| life.memory(day));
            assert!(highest.iter().all(|(_, memory)| *memory <= LIMIT + 1e-9));
        }
        for day in 0..6 {
            let day = f64::from(day);
            let kills = killed
                .iter()
                .filter(|life| (day..day + 1.0).contains(&life.to));
            assert!(kills.count() >= 2, "day {day}");
        }
    }

    #[test]
    fn the_bands_come_to_the_limit_where_heron_is_killed() {
        assert!((Band::Files.top(KILLED_AT) - LIMIT).abs() < 1e-9);
        for (x, top) in points(0.0, KILLED_AT, |x| Band::Files.top(x)) {
            assert!(top <= LIMIT + 1e-9, "{top} at {x}");
        }
    }

    #[test]
    fn after_the_fix_heron_stays_near_20_and_the_cache_peaks_at_96() {
        let time = 45.0;
        let own = points(0.0, 1.0, |x| own_memory(time, x));
        assert!(own.iter().all(|(_, memory)| (memory - IDLE).abs() < 2.0));
        let all = points(0.0, 1.0, |x| with_cache(time, x));
        assert!(all.iter().all(|(_, memory)| *memory <= PEAK + 1e-9));
        assert!((with_cache(time, 0.88) - PEAK).abs() < 1e-9);
        assert!((with_cache(time, 1.0) - own_memory(time, 1.0)).abs() < 1e-9);
        for ((x, own), (_, all)) in own.iter().zip(&all) {
            assert!(all + 1e-9 >= *own, "the cache is under Heron at {x}");
        }
    }

    #[test]
    fn a_track_passes_through_its_keys_and_holds_at_its_ends() {
        let keys = [
            (1.0, 10.0, Way::Soft),
            (2.0, 20.0, Way::Straight),
            (4.0, 0.0, Way::Soft),
        ];
        for (time, value) in [
            (0.0, 10.0),
            (1.0, 10.0),
            (1.5, 15.0),
            (2.0, 20.0),
            (3.0, 10.0),
            (9.0, 0.0),
        ] {
            assert!((track(time, keys) - value).abs() < 1e-9, "at {time}");
        }
    }
}
