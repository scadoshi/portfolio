//! The hand that drags a card, which is Zwipe's own JavaScript: `assets/zwipe_swipe.js`. The page
//! asks it about every press, move and release. A test has the same file run without a browser.

use dioxus::prelude::*;
use serde::Deserialize;

use super::flight::{Pose, Room};

/// The app's swipe, whole, as the page loads it.
pub(crate) const SCRIPT: Asset = asset!(
    "/assets/zwipe_swipe.js",
    AssetOptions::js().with_minify(false)
);

/// A way to swipe, by the name the app gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Swipe {
    Left,
    Right,
    Up,
    Down,
}

/// A step of the app's release that has run, named as the file's `ran(` lines name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Step {
    Moved,
    Dist,
    Speed,
    Flick,
    Aim,
    /// The way is asked for. [`Step::Way`] is the answer.
    Asked,
    Angle,
    Near,
    Nearest,
    Way,
    Unread,
    Undo,
    Path,
    Told,
}

/// What the steps worked out. A step that did not run, or came to `null`, has `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub(crate) struct Values {
    /// Where the card is from its press, across and down, in pixels.
    pub moved: Option<(f64, f64)>,
    /// How far the card is from its press, in pixels.
    pub dist: Option<f64>,
    /// How fast it went, in pixels per second, flick or not.
    pub speed: Option<f64>,
    /// The speed of a flick.
    pub flick: Option<f64>,
    /// What the angle is read from, when it went far or fast enough.
    pub aim: Option<(f64, f64)>,
    /// The angle, in degrees up from the right.
    pub angle: Option<f64>,
    pub way: Option<Swipe>,
    /// How many frames the flight is drawn from.
    pub path: Option<u32>,
}

/// What a release came to, or would come to.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub(crate) struct Answer {
    /// The steps that ran, in order.
    pub lines: Vec<Step>,
    pub values: Values,
    /// What the app was told: a throw or an undo starts with 0, a tap with 1.
    told: Option<Vec<f64>>,
    /// The points of a thrown card's path: across, down and the turn.
    flown: Option<Vec<(f64, f64, f64)>>,
    /// What the held card last told the dock: the way it leans, by the app's number for it, and how
    /// much of the way it has gone.
    lean: (u8, f64),
}

impl Answer {
    /// The swipe that the app was told of.
    pub(crate) fn swipe(&self) -> Option<Swipe> {
        let is_swipe = self.told.as_ref()?.first().is_some_and(|kind| *kind < 0.5);
        self.values.way.filter(|_| is_swipe)
    }

    /// The way the held card leaned, if any, and its share of the way, from 0 to 1.
    pub(crate) fn lean(&self) -> (Option<Swipe>, f64) {
        let (way, share) = self.lean;
        let way = match way {
            0 => Some(Swipe::Left),
            1 => Some(Swipe::Right),
            2 => Some(Swipe::Up),
            3 => Some(Swipe::Down),
            _ => None,
        };
        (way, share)
    }

    /// Whether the app took it for a tap.
    pub(crate) fn is_tap(&self) -> bool {
        self.told.is_some() && self.swipe().is_none()
    }

    /// Where a thrown card goes, from its rest.
    pub(crate) fn path(&self) -> Vec<Pose> {
        let points = self.flown.iter().flatten();
        points.map(|&(x, y, turn)| Pose { x, y, turn }).collect()
    }
}

/// The file, on the page.
#[cfg(target_arch = "wasm32")]
mod script {
    use web_sys::wasm_bindgen::JsValue;
    use web_sys::wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen(wasm_bindgen = web_sys::wasm_bindgen)]
    extern "C" {
        #[derive(Debug)]
        pub(super) type Script;

        #[wasm_bindgen(js_name = zwipeSwipe, catch)]
        pub(super) fn zwipe_swipe() -> Result<Script, JsValue>;

        #[wasm_bindgen(method)]
        pub(super) fn press(
            this: &Script,
            x: f64,
            y: f64,
            ms: f64,
            left: f64,
            top: f64,
            width: f64,
            height: f64,
            window_width: f64,
            window_height: f64,
        ) -> Option<f64>;

        #[wasm_bindgen(method, js_name = "move")]
        pub(super) fn drag(this: &Script, x: f64, y: f64, ms: f64);

        #[wasm_bindgen(method)]
        pub(super) fn would(this: &Script, x: f64, y: f64, ms: f64) -> String;

        #[wasm_bindgen(method)]
        pub(super) fn release(this: &Script, x: f64, y: f64, ms: f64) -> String;
    }

    /// A new hand, or none while the file has yet to load.
    pub(super) fn open() -> Option<Script> {
        zwipe_swipe().ok()
    }
}

/// The file, in an engine of its own, so the tests hear what the page would.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[expect(clippy::unwrap_used, reason = "only the tests have it")]
mod script {
    use std::fmt;

    use rquickjs::{Context, FromJs, Runtime};

    pub(super) struct Script(Context);

    impl fmt::Debug for Script {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("Script")
        }
    }

    impl Script {
        fn run<T: for<'js> FromJs<'js>>(&self, code: &str) -> T {
            self.0.with(|ctx| ctx.eval(code).unwrap())
        }

        #[expect(clippy::too_many_arguments, reason = "as the page's own")]
        pub(super) fn press(
            &self,
            x: f64,
            y: f64,
            ms: f64,
            left: f64,
            top: f64,
            width: f64,
            height: f64,
            window_width: f64,
            window_height: f64,
        ) -> Option<f64> {
            self.run(&format!(
                "hand.press({x}, {y}, {ms}, {left}, {top}, {width}, {height}, {window_width}, {window_height})"
            ))
        }

        pub(super) fn drag(&self, x: f64, y: f64, ms: f64) {
            self.run::<()>(&format!("hand.move({x}, {y}, {ms}); undefined"));
        }

        pub(super) fn would(&self, x: f64, y: f64, ms: f64) -> String {
            self.run(&format!("hand.would({x}, {y}, {ms})"))
        }

        pub(super) fn release(&self, x: f64, y: f64, ms: f64) -> String {
            self.run(&format!("hand.release({x}, {y}, {ms})"))
        }
    }

    pub(super) fn open() -> Option<Script> {
        let script = Script(Context::full(&Runtime::new().ok()?).ok()?);
        let file = include_str!("../../assets/zwipe_swipe.js");
        script.run::<()>(&format!(
            "var window = globalThis;\n{file}\nvar hand = zwipeSwipe(); undefined"
        ));
        Some(script)
    }
}

/// Without a browser there is no JavaScript to ask, and the page is drawn at rest.
#[cfg(not(any(test, target_arch = "wasm32")))]
mod script {
    #[derive(Debug)]
    pub(super) enum Script {}

    impl Script {
        #[expect(clippy::too_many_arguments, reason = "as the page's own")]
        pub(super) fn press(
            &self,
            _x: f64,
            _y: f64,
            _ms: f64,
            _left: f64,
            _top: f64,
            _width: f64,
            _height: f64,
            _window_width: f64,
            _window_height: f64,
        ) -> Option<f64> {
            match *self {}
        }

        pub(super) fn drag(&self, _x: f64, _y: f64, _ms: f64) {
            match *self {}
        }

        pub(super) fn would(&self, _x: f64, _y: f64, _ms: f64) -> String {
            match *self {}
        }

        pub(super) fn release(&self, _x: f64, _y: f64, _ms: f64) -> String {
            match *self {}
        }
    }

    pub(super) fn open() -> Option<Script> {
        None
    }
}

/// A hand that has taken a card. Points are the window's, in pixels, and times in milliseconds.
#[derive(Debug)]
pub(crate) struct Hand {
    script: script::Script,
    /// How far the card turns for each pixel it goes across, in degrees.
    pub turn_per_px: f64,
}

impl Hand {
    /// Takes the card that rests in `room`. `None` when the app would leave it, or while the file
    /// has yet to load.
    pub(crate) fn take((x, y): (f64, f64), ms: f64, room: Room) -> Option<Self> {
        let script = script::open()?;
        let Room {
            left,
            top,
            width,
            height,
            window,
        } = room;
        let turn_per_px = script.press(x, y, ms, left, top, width, height, window.0, window.1)?;
        Some(Self {
            script,
            turn_per_px,
        })
    }

    /// The finger is at a new point.
    pub(crate) fn drag(&self, (x, y): (f64, f64), ms: f64) {
        self.script.drag(x, y, ms);
    }

    /// What letting go there would come to. The card stays held.
    pub(crate) fn would(&self, (x, y): (f64, f64), ms: f64) -> Option<Answer> {
        serde_json::from_str(&self.script.would(x, y, ms)).ok()
    }

    /// Lets go there.
    pub(crate) fn release(&self, (x, y): (f64, f64), ms: f64) -> Option<Answer> {
        serde_json::from_str(&self.script.release(x, y, ms)).ok()
    }
}
