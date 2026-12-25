//! Zwipe's swipe: the app's own Rust for what a release comes to, and the parts around it that the
//! app runs in JavaScript.

pub(crate) mod card_motion;
#[expect(
    clippy::unnecessary_lazy_evaluations,
    reason = "Zwipe's lines stay as they are there"
)]
pub(crate) mod dynamic_swipe;
pub(crate) mod flight;
pub(crate) mod swipe_stack;
