//! How a chart moves from one set of numbers to another.

use std::time::Duration;

use dioxus::core::Task;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::components::demo_motion;

/// How long a chart takes to move to new numbers.
const GLIDE: Duration = Duration::from_millis(400);

/// A move of a chart's values, each from where it stands to its new place.
#[derive(Clone, Debug, PartialEq)]
struct Glide {
    from: Vec<f64>,
    to: Vec<f64>,
    lasts: Duration,
}

impl Glide {
    /// The move from `from` to `to`, which is over at once for a visitor who wants no motion.
    fn new(from: Vec<f64>, to: Vec<f64>, is_reduced: bool) -> Self {
        let lasts = if is_reduced { Duration::ZERO } else { GLIDE };
        Self { from, to, lasts }
    }

    /// Whether every value is in its new place after `played`.
    fn is_over(&self, played: Duration) -> bool {
        played >= self.lasts
    }

    /// The values after `played`.
    fn at(&self, played: Duration) -> Vec<f64> {
        if self.is_over(played) {
            return self.to.clone();
        }
        let part = demo_motion::ease(played.as_secs_f64() / self.lasts.as_secs_f64());
        let values = self.from.iter().zip(&self.to);
        values
            .map(|(from, to)| (to - from).mul_add(part, *from))
            .collect()
    }
}

/// The values a chart draws on its way to `target`. A new target eases from whatever is drawn, so
/// one that comes midway never jumps. The first is drawn as it is.
pub(crate) fn use_glide(target: &[f64]) -> Vec<f64> {
    let target = target.to_vec();
    let mut shown = use_signal(|| target.clone());
    let mut running = use_signal(|| None::<Task>);
    use_effect(use_reactive!(|target| {
        if let Some(task) = running.take() {
            task.cancel();
        }
        let from = shown.peek().clone();
        if from == target {
            return;
        }
        let glide = Glide::new(from, target, demo_motion::is_reduced());
        if glide.is_over(Duration::ZERO) {
            shown.set(glide.to);
            return;
        }
        let start = demo_motion::clock();
        running.set(Some(spawn(async move {
            loop {
                TimeoutFuture::new(demo_motion::FRAME).await;
                let played = demo_motion::clock().saturating_sub(start);
                shown.set(glide.at(played));
                if glide.is_over(played) {
                    return;
                }
            }
        })));
    }));
    shown()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FROM: [f64; 3] = [40.0, 200.0, 90.0];
    const TO: [f64; 3] = [100.0, 60.0, 90.0];

    /// The eased curve comes within a hair of its start, which no screen can show.
    fn assert_close(got: &[f64], want: &[f64]) {
        assert_eq!(got.len(), want.len());
        let mut pairs = got.iter().zip(want);
        assert!(
            pairs.all(|(a, b)| (a - b).abs() < 0.01),
            "{got:?}, not {want:?}"
        );
    }

    #[test]
    fn values_ease_from_the_old_numbers_to_the_new_without_overshooting() {
        let glide = Glide::new(FROM.to_vec(), TO.to_vec(), false);
        assert_close(&glide.at(Duration::ZERO), &FROM);
        assert_eq!(glide.at(GLIDE), TO);
        let frames: Vec<Vec<f64>> = (0..=40)
            .map(|tick| glide.at(Duration::from_millis(tick * 10)))
            .collect();
        assert!(frames.is_sorted_by(|a, b| a[0] < b[0] && a[1] > b[1]));
        assert!(
            frames
                .iter()
                .all(|values| values[2].to_bits() == 90.0f64.to_bits())
        );
    }

    #[test]
    fn a_press_midway_goes_on_from_where_the_values_are() {
        let first = Glide::new(FROM.to_vec(), TO.to_vec(), false);
        let midway = first.at(Duration::from_millis(60));
        assert!(midway[0] > FROM[0] && midway[0] < TO[0], "{midway:?}");
        let back = Glide::new(midway.clone(), FROM.to_vec(), false);
        assert_close(&back.at(Duration::ZERO), &midway);
        assert_eq!(back.at(GLIDE), FROM);
    }

    #[test]
    fn reduced_motion_is_at_the_new_numbers_at_once() {
        let glide = Glide::new(FROM.to_vec(), TO.to_vec(), true);
        assert!(glide.is_over(Duration::ZERO));
        assert_eq!(glide.at(Duration::ZERO), TO);
    }
}
