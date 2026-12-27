//! Home's hand of cards in the kit's card viewer: which card is up, which one
//! comes next, and the viewer that shows it.

use dioxus::prelude::*;
use orangui::{CARD_VIEWER_CSS, CardSource, CardViewer};

use crate::components::hand::{BACK, CARDS};

/// The card of the hand that is up in the viewer, and the one to follow it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Raised {
    card: Option<usize>,
    next: Option<usize>,
    /// How many times a card has been opened, which names each opening.
    opens: u32,
}

impl Raised {
    /// The card that is up, from the press that asked for it until it is home.
    pub(crate) fn card(self) -> Option<usize> {
        self.card
    }

    /// A press on `card`. While another is on its way home, `going_home`, it
    /// waits its turn. While another is still leaving the hand it takes over,
    /// and a second press on the one that is leaving changes nothing.
    pub(crate) fn press(&mut self, card: usize, going_home: bool) {
        if self.card.is_some() && going_home {
            self.next = Some(card);
        } else if self.card != Some(card) {
            self.open(card);
        }
    }

    /// The card that was up is home, so the one waiting opens.
    fn land(&mut self) {
        self.card = None;
        if let Some(card) = self.next.take() {
            self.open(card);
        }
    }

    fn open(&mut self, card: usize) {
        self.card = Some(card);
        self.opens = self.opens.wrapping_add(1);
    }
}

/// Whether the viewer's card is on its way back to the hand.
#[cfg(target_arch = "wasm32")]
pub(super) fn going_home() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|page| page.query_selector(".card-viewer[data-leaving]").ok()?)
        .is_some()
}

/// Without a browser no card moves.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn going_home() -> bool {
    false
}

/// Where hand card `card` leaves from and lands: its face, raised in its gap,
/// once nothing in the hand lies over it.
fn source(card: usize) -> CardSource {
    let slot = format!(".hand-slot[data-card='{card}']");
    CardSource::new(format!("{slot} .hand-face"))
        .clear_when(format!("{slot}[data-over]"))
        .leaves_gap()
}

/// The viewer for the hand that shares `raised`. It goes at the page's top
/// level, since the hand's own boxes stack under the header.
#[component]
pub(crate) fn HandViewer(raised: Signal<Raised>) -> Element {
    let up = raised();
    rsx! {
        document::Style { {CARD_VIEWER_CSS} }
        if let Some(card) = up.card {
            HandCard { key: "{up.opens}", card, on_close: move |()| raised.write().land() }
        }
    }
}

/// Loads a picture and answers whether it is ready to draw.
const LOAD_JS: &str = r"
const picture = new Image();
picture.src = await dioxus.recv();
dioxus.send(await picture.decode().then(() => true, () => false));
";

/// One opening of one card. The hand's own picture shows until the large one is
/// ready to draw.
#[component]
fn HandCard(card: usize, on_close: EventHandler<()>) -> Element {
    let mut sharp = use_signal(|| false);
    use_future(move || async move {
        let Some(shown) = CARDS.get(card) else { return };
        let mut load = document::eval(LOAD_JS);
        if load.send(shown.large.to_string()).is_ok() && load.recv().await.unwrap_or(false) {
            sharp.set(true);
        }
    });
    let Some(shown) = CARDS.get(card) else {
        return rsx! {};
    };
    let front = if sharp() { shown.large } else { shown.src };
    rsx! {
        CardViewer {
            source: source(card),
            front: front.to_string(),
            name: shown.name,
            back: BACK.to_string(),
            foil: shown.foil,
            on_close,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_press_on_a_card_leaving_the_hand_opens_it_once() {
        let mut raised = Raised::default();
        raised.press(2, false);
        let once = raised;
        raised.press(2, false);
        assert_eq!(raised, once);
        raised.land();
        assert_eq!(raised.card(), None);
    }

    #[test]
    fn another_card_takes_over_from_one_still_in_the_hand() {
        let mut raised = Raised::default();
        raised.press(2, false);
        raised.press(0, false);
        assert_eq!((raised.card(), raised.opens), (Some(0), 2));
        raised.land();
        assert_eq!(raised.card(), None);
    }

    #[test]
    fn a_card_pressed_while_one_goes_home_opens_next() {
        let mut raised = Raised::default();
        raised.press(2, false);
        raised.press(3, true);
        assert_eq!(raised.card(), Some(2), "the first is not home yet");
        raised.land();
        assert_eq!((raised.card(), raised.opens), (Some(3), 2));
    }

    #[test]
    fn the_same_card_opens_again_under_a_new_name() {
        let mut raised = Raised::default();
        raised.press(1, false);
        raised.press(1, true);
        raised.land();
        assert_eq!((raised.card(), raised.opens), (Some(1), 2));
    }
}
