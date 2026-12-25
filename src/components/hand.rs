//! Four Magic cards fanned like a hand. The card under the pointer comes out
//! upright while the cards beside it part, tilts toward the pointer, can be
//! dragged anywhere, and flies back into its open place when let go. On Home a
//! press, or Enter with the keyboard, opens the card in the kit's viewer
//! ([`crate::components::hand_viewer`]).
//!
//! The Rust side decides which card is lit or held and where the pointer is.
//! [`MOTION_JS`] moves the cards, and `main.css` draws them.

use dioxus::prelude::*;

use crate::components::hand_viewer::{self, Raised};

/// One card of the hand.
pub(super) struct Card {
    /// The picture the hand draws.
    pub(super) src: Asset,
    /// The same picture at 745px wide, the largest Scryfall has, for the viewer.
    pub(super) large: Asset,
    pub(super) name: &'static str,
    alt: &'static str,
    /// Whether the printing is a foil, which the viewer gives a sheen. One sold
    /// both ways counts as the nonfoil, as it does in Zwipe.
    pub(super) foil: bool,
    /// Place in the fan, in cards from its middle.
    place: f64,
    /// Turn in degrees.
    turn: f64,
    /// How far it hangs below the middle of the arc, in card widths.
    drop: f64,
}

/// Left to right, each over the one before it.
pub(super) const CARDS: [Card; 4] = [
    Card {
        src: asset!("/assets/cards/isshin328.jpg"),
        large: asset!("/assets/cards/isshin328-large.jpg"),
        name: "Isshin, Two Heavens as One",
        alt: "Isshin, Two Heavens as One, in its samurai showcase printing",
        foil: false,
        place: -1.5,
        turn: -10.5,
        drop: 0.108,
    },
    Card {
        src: asset!("/assets/cards/satya.jpg"),
        large: asset!("/assets/cards/satya-large.jpg"),
        name: "Satya, Aetherflux Genius",
        alt: "Satya, Aetherflux Genius",
        foil: false,
        place: -0.5,
        turn: -3.5,
        drop: 0.012,
    },
    Card {
        src: asset!("/assets/cards/themb-slx.jpg"),
        large: asset!("/assets/cards/themb-slx-large.jpg"),
        name: "Themberchaud",
        alt: "Themberchaud",
        foil: false,
        place: 0.5,
        turn: 3.5,
        drop: 0.012,
    },
    Card {
        src: asset!("/assets/cards/shorikai.jpg"),
        large: asset!("/assets/cards/shorikai-large.jpg"),
        name: "Shorikai, Genesis Engine",
        alt: "Shorikai, Genesis Engine",
        foil: false,
        place: 1.5,
        turn: 10.5,
        drop: 0.108,
    },
];

/// Moves the cards, installed once per page as `window.__cardHand`, which takes
/// in every hand it has not met. It reads `lit`, `held` and the pull from the
/// markup and writes these for the sheet:
///
/// - `data-lift` on a card that is out: upright, raised and grown.
/// - `data-over` on a card in front of the others.
/// - `--give` on each card: how far it stands aside.
/// - `--grab-x`, `--grab-y`, `--from-x`, `--from-y` and `--lean` on a dragged card:
///   where it is gripped, where it was caught and how far it swings.
/// - `--follow` on a dragged card: how much of the pull it has taken up, from 0
///   to 1. A grabbed card rises in its gap first, then catches up to the pointer.
/// - `data-up` on the hand while any card is off its resting place.
///
/// A card changes its place in the stack only in a frame where it lies clear of
/// every card it passes, in that frame and the one before, and starts home only
/// in the frame after it drops back, so no card cuts through another. The hand parts by the least that clears the card once it is
/// `CLEAR` of the way out, and stays parted while the card is dragged and until
/// it has flown home. The next card waits until the last one is on its way back
/// in. Under `prefers-reduced-motion` cards switch places with no slide and
/// nothing is dragged.
const MOTION_JS: &str = r"if (!window.__cardHand) {
  const CLEAR = 0.85, GAP = 3, SLACK = 1, STEP = 2, EDGE = 4, RISE_REM = 1.5, GROW = 1.06, CATCH_UP = 140;
  const LEAN = 8, FLY_LEAST = 340, FLY_MOST = 640, FLY_EASE = 'cubic-bezier(0.3, 0, 0.25, 1)';
  const states = new WeakMap();
  const still = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
  const num = (el, name) => parseFloat(el.style.getPropertyValue(name)) || 0;
  const slots = (hand) => [...hand.querySelectorAll(':scope > .hand-slot')];
  const dragOf = (slot) => slot.querySelector('.hand-drag');
  const cardOf = (slot) => slot.querySelector('.hand-card');
  const isOut = (slot) => slot.dataset.lift === 'out';
  const isOver = (slot) => slot.hasAttribute('data-over');
  const isHeld = (slot) => slot.classList.contains('held');
  const corners = (w, h) => [[-w / 2, 0], [w / 2, 0], [w / 2, -h], [-w / 2, -h]];
  const matrix = (el) => { const t = getComputedStyle(el).transform; return new DOMMatrix(t === 'none' ? undefined : t); };
  const path = (slot, p) => {
    const r = slot.getBoundingClientRect(), w = r.width, h = r.height;
    const root = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    const drop = num(slot, '--drop') * w, a = num(slot, '--turn') * Math.PI / 180 * (1 - p);
    const rise = p * (drop + RISE_REM * root), scale = 1 + p * (GROW - 1), c = Math.cos(a), s = Math.sin(a);
    return corners(w, h).map(([x, y]) => [x * scale, y * scale - rise])
      .map(([x, y]) => [r.left + w / 2 + x * c - y * s, r.bottom + drop + x * s + y * c]);
  };
  const drawn = (slot) => {
    const r = slot.getBoundingClientRect(), m = matrix(dragOf(slot)).multiply(matrix(cardOf(slot)));
    return corners(r.width, r.height).map(([x, y]) => {
      const q = m.transformPoint(new DOMPoint(x, y));
      return [r.left + r.width / 2 + q.x, r.bottom + q.y];
    });
  };
  const moved = (quad, dx) => quad.map(([x, y]) => [x + dx, y]);
  const apart = (a, b, gap) => {
    for (const q of [a, b]) for (let i = 0; i < q.length; i++) {
      const [x1, y1] = q[i], [x2, y2] = q[(i + 1) % q.length];
      const nx = y2 - y1, ny = x1 - x2, len = Math.hypot(nx, ny) || 1;
      const span = (p) => { const d = p.map(([x, y]) => (x * nx + y * ny) / len); return [Math.min(...d), Math.max(...d)]; };
      const [amin, amax] = span(a), [bmin, bmax] = span(b);
      if (amax + gap <= bmin || bmax + gap <= amin) return true;
    }
    return false;
  };
  const parting = (list, slot) => {
    const at = list.indexOf(slot), none = list.map(() => 0);
    const rest = list.map((s) => path(s, 0)), near = path(slot, CLEAR), full = path(slot, 1);
    const xs = (q) => q.map((p) => p[0]);
    const left = rest.map((q) => Math.max(0, Math.min(...xs(q)) - EDGE));
    const right = rest.map((q) => Math.max(0, document.documentElement.clientWidth - EDGE - Math.max(...xs(q))));
    left[at] = Math.min(left[at], Math.max(0, Math.min(...xs(full)) - EDGE));
    const most = Math.min(left[at], at > 0 ? left[at - 1] : Infinity), width = slot.offsetWidth;
    const others = list.map((s, k) => k > at && isOut(s) ? [rest[k], path(s, 1)] : [rest[k]]);
    for (const bound of [true, false]) {
      for (let total = 0; total <= 4 * width; total += STEP) {
        const l = Math.min(total / 2, most), r = total - l;
        const give = list.map((_, k) => k < at - 1 ? -Math.min(l, left[k]) : k <= at ? -l : bound ? Math.min(r, right[k]) : r);
        const clears = list.every((_, k) => k <= at || others[k].every((q) =>
          apart(moved(near, give[at] * CLEAR), moved(q, give[k] * CLEAR), GAP) && apart(moved(full, give[at]), moved(q, give[k]), GAP)));
        if (clears) return give;
      }
    }
    return none;
  };
  const part = (list) => {
    const gives = list.filter(isOut).map((slot) => parting(list, slot));
    list.forEach((slot, k) => {
      const give = gives.reduce((sum, g) => sum + g[k], 0);
      if (give) slot.style.setProperty('--give', give.toFixed(1) + 'px');
      else slot.style.removeProperty('--give');
    });
  };
  const place = (list, slot, over) => (over ? list.length : 0) + list.indexOf(slot);
  const passes = (list, quads, slot, over) => list.every((other, k) => {
    if (other === slot) return true;
    const there = place(list, other, isOver(other));
    if ((place(list, slot, isOver(slot)) > there) === (place(list, slot, over) > there)) return true;
    return apart(quads[list.indexOf(slot)], quads[k], GAP - SLACK);
  });
  const clear = (m, list, slot, over) =>
    passes(list, m.quads, slot, over) && (!m.prev || passes(list, m.prev, slot, over));
  const grip = (m, slot) => {
    const r = slot.getBoundingClientRect(), drag = dragOf(slot);
    const was = m.flights.has(slot) ? matrix(drag) : new DOMMatrix();
    const [x, y] = (drag.dataset.from || '').split(' ').map(Number);
    const gx = (x || 0) - r.left - r.width / 2, gy = (y || 0) - r.bottom;
    const at = was.transformPoint(new DOMPoint(gx, gy)), lean = Math.atan2(was.b, was.a) * 180 / Math.PI;
    m.flights.get(slot)?.cancel();
    m.flights.delete(slot);
    m.grips.set(slot, { gx, gy, ox: at.x - gx, oy: at.y - gy, x: num(drag, '--dx'), y: num(drag, '--dy'), v: 0, lean, t: 0, follow: isOver(slot) ? 1 : 0, free: 0 });
    slot.style.setProperty('--follow', isOver(slot) ? 1 : 0);
    for (const [name, value] of [['--grab-x', gx], ['--grab-y', gy], ['--from-x', at.x - gx], ['--from-y', at.y - gy]]) slot.style.setProperty(name, value + 'px');
    slot.style.setProperty('--lean', lean.toFixed(2) + 'deg');
  };
  const swing = (g, slot, now) => {
    const drag = dragOf(slot), x = num(drag, '--dx'), y = num(drag, '--dy');
    if (x !== g.x && g.t) g.v = g.v * 0.5 + (x - g.x) / Math.max(1, now - g.t) * 0.5;
    g.v = isOver(slot) ? g.v * 0.8 : 0;
    g.lean += (Math.max(-LEAN, Math.min(LEAN, g.v * 6)) - g.lean) * 0.25;
    Object.assign(g, { x, y, t: now });
    if (g.follow < 1 && isOver(slot)) {
      g.free = g.free || now;
      const k = Math.min(1, (now - g.free) / CATCH_UP);
      g.follow = k * k * (3 - 2 * k);
      slot.style.setProperty('--follow', g.follow.toFixed(3));
    }
    slot.style.setProperty('--lean', g.lean.toFixed(2) + 'deg');
  };
  const fly = (hand, m, slot) => {
    const g = m.grips.get(slot);
    m.grips.delete(slot);
    for (const name of ['--grab-x', '--grab-y', '--from-x', '--from-y', '--lean', '--follow']) slot.style.removeProperty(name);
    if (!g || still()) return;
    const x = g.x * g.follow + g.ox, y = g.y * g.follow + g.oy;
    const pose = (dx, dy, lean) => `translate(${dx + g.gx}px, ${dy + g.gy}px) rotate(${lean}deg) translate(${-g.gx}px, ${-g.gy}px)`;
    const duration = Math.min(FLY_MOST, Math.max(FLY_LEAST, 260 + Math.hypot(x, y) * 0.6));
    const flight = dragOf(slot).animate({ transform: [pose(x, y, g.lean), pose(0, 0, 0)] }, { duration, easing: FLY_EASE });
    m.flights.set(slot, flight);
    flight.finished.then(() => {
      if (m.flights.get(slot) !== flight) return;
      m.flights.delete(slot);
      update(hand);
    }).catch(() => {});
  };
  const update = (hand, inFrame = false) => {
    const m = states.get(hand), list = slots(hand);
    if (!m || !hand.isConnected) return;
    if (still()) {
      const up = list.find(isHeld) || list.find((s) => s.classList.contains('lit'));
      for (const slot of list) {
        if (slot === up) slot.dataset.lift = 'out'; else delete slot.dataset.lift;
        slot.toggleAttribute('data-over', slot === up);
      }
      part(list);
      hand.toggleAttribute('data-up', !!up);
      return;
    }
    for (const slot of list) {
      if (isHeld(slot) && !m.grips.has(slot)) grip(m, slot);
      else if (!isHeld(slot) && m.grips.has(slot)) fly(hand, m, slot);
    }
    m.quads = list.map(drawn);
    const busy = (slot) => isHeld(slot) || m.flights.has(slot);
    let changed = false;
    for (const slot of list) {
      if (!isOut(slot) || busy(slot) || (slot.classList.contains('lit') && !list.some((s) => s !== slot && busy(s)))) {
        m.sinking.delete(slot);
        continue;
      }
      if (!inFrame) continue;
      if (m.sinking.delete(slot)) {
        delete slot.dataset.lift;
        changed = true;
      } else if (clear(m, list, slot, false)) {
        slot.removeAttribute('data-over');
        m.sinking.add(slot);
      }
    }
    for (const slot of list) {
      const wanted = isHeld(slot) || (slot.classList.contains('lit') && !list.some((s) => s !== slot && (isOut(s) || isOver(s))));
      if (!wanted || isOut(slot)) continue;
      slot.dataset.lift = 'out';
      changed = true;
    }
    if (changed) part(list);
    if (inFrame) for (const slot of list) if (isOut(slot) && !isOver(slot) && !m.sinking.has(slot) && clear(m, list, slot, true)) slot.setAttribute('data-over', '');
    if (list.some((s) => isOut(s) || busy(s))) hand.setAttribute('data-up', '');
    if (!m.raf) m.raf = requestAnimationFrame((time) => tick(hand, time));
  };
  const tick = (hand, now) => {
    const m = states.get(hand), list = slots(hand);
    m.raf = 0;
    if (!hand.isConnected) return;
    for (const [slot, g] of m.grips) if (isHeld(slot)) swing(g, slot, now);
    const moving = m.grips.size || m.flights.size || list.some((slot) => cardOf(slot).getAnimations().length);
    const waiting = list.some((slot) => isOut(slot) !== isOver(slot) || (isOut(slot) && !slot.classList.contains('lit') && !isHeld(slot)) || (slot.classList.contains('lit') && !isOut(slot)));
    if (moving || waiting) update(hand, true);
    else if (!list.some(isOut)) hand.removeAttribute('data-up');
    m.prev = m.quads;
  };
  window.__cardHand = () => {
    for (const hand of document.querySelectorAll('.hand')) {
      if (states.has(hand)) continue;
      states.set(hand, { raf: 0, quads: null, prev: null, grips: new Map(), flights: new Map(), sinking: new Set() });
      new MutationObserver(() => update(hand)).observe(hand, { attributes: true, attributeFilter: ['class'], subtree: true });
      update(hand);
    }
  };
  addEventListener('resize', () => { for (const hand of document.querySelectorAll('.hand')) if (states.has(hand)) part(slots(hand)); });
}
window.__cardHand();";

/// The most a card tilts, in degrees, with the pointer at an edge.
const MAX_TILT: f64 = 6.0;

/// A card being pulled out: which pointer holds which card, where it took
/// hold and how far it has moved since.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Pull {
    pointer: i32,
    card: usize,
    from: (f64, f64),
    by: (f64, f64),
    /// Whether moving any way pulls the card. A touch pulls only sideways, since
    /// up and down scrolls the page.
    any_way: bool,
    /// Whether it has moved too far to be a press, even if it came back since.
    strayed: bool,
}

/// A pointer over a card: where it is, as the tilt it asks for and as a
/// percentage of the card for the shine.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Aim {
    card: usize,
    tilt: (f64, f64),
    shine: (f64, f64),
}

/// How far a card must travel sideways, in px, before it counts as pulled and
/// pops out of the hand. Until then a touch might still be a scroll.
const ARM: f64 = 8.0;

/// How far a mouse must move a card, in px, before a press is a pull.
const MOUSE_ARM: f64 = 6.0;

impl Pull {
    /// Whether the card has travelled far enough to show as held.
    fn armed(self) -> bool {
        self.by.0.abs() >= ARM || (self.any_way && self.by.0.hypot(self.by.1) > MOUSE_ARM)
    }
}

/// The pull a press starts: only the primary button or a touch takes hold,
/// and only when nothing is held already, so a second finger or a right click
/// leaves the pull alone.
fn begin(
    held: Option<Pull>,
    pointer: i32,
    card: usize,
    primary: bool,
    at: (f64, f64),
) -> Option<Pull> {
    (held.is_none() && primary).then_some(Pull {
        pointer,
        card,
        from: at,
        by: (0.0, 0.0),
        any_way: false,
        strayed: false,
    })
}

/// The pull after `pointer` moved to `at`, with or without a button down. A
/// different pointer changes nothing, and a move with nothing pressed means the
/// release was lost (an alt-tab, a context menu), so the pull ends.
fn follow(held: Option<Pull>, pointer: i32, at: (f64, f64), pressed: bool) -> Option<Pull> {
    let held = held?;
    if held.pointer != pointer {
        return Some(held);
    }
    let moved = Pull {
        by: (at.0 - held.from.0, at.1 - held.from.1),
        ..held
    };
    pressed.then_some(Pull {
        strayed: held.strayed || moved.armed() || moved.by.0.hypot(moved.by.1) >= ARM,
        ..moved
    })
}

/// Whether a pointer over a card lights it: a mouse or pen does, when nothing
/// is being pulled. A touch has no hover, and while a card is held no other
/// card lights.
fn lights(held: Option<Pull>, touch: bool) -> bool {
    !touch && held.is_none()
}

/// The pull a pointer's end or cancel leaves: only the holding pointer ends it.
fn end(held: Option<Pull>, pointer: i32) -> Option<Pull> {
    held.filter(|held| held.pointer != pointer)
}

/// Where a pointer at `(x, y)` inside a card of `size` points: the degrees it
/// tilts toward it, zero at the middle, and the position as percentages. The
/// sheet turns the card so that the side under the pointer comes forward.
fn aim(card: usize, (x, y): (f64, f64), (width, height): (f64, f64)) -> Aim {
    let across = (x / width.max(1.0) - 0.5).clamp(-0.5, 0.5);
    let down = (y / height.max(1.0) - 0.5).clamp(-0.5, 0.5);
    Aim {
        card,
        tilt: (-down * 2.0 * MAX_TILT, across * 2.0 * MAX_TILT),
        shine: ((across + 0.5) * 100.0, (down + 0.5) * 100.0),
    }
}

/// The slot an event happened in, found from its target: Dioxus runs handlers
/// after the browser has finished dispatching, when the event's current target
/// is already gone.
#[cfg(target_arch = "wasm32")]
fn slot_of(event: &PointerEvent) -> Option<(web_sys::PointerEvent, web_sys::Element)> {
    use dioxus::web::WebEventExt;
    use web_sys::wasm_bindgen::JsCast;

    let web = event.try_as_web_event()?;
    let slot = web
        .target()?
        .dyn_into::<web_sys::Element>()
        .ok()?
        .closest(".hand-slot")
        .ok()??;
    Some((web, slot))
}

/// The slot's laid-out size, which the tilt is measured against.
#[cfg(target_arch = "wasm32")]
fn size_of(event: &PointerEvent) -> (f64, f64) {
    slot_of(event).map_or((1.0, 1.0), |(_, slot)| {
        (
            f64::from(slot.client_width()),
            f64::from(slot.client_height()),
        )
    })
}

/// Takes the pointer for the slot under it, so a drag keeps following it
/// outside the card and the window. The browser drops the capture when the
/// pointer goes up.
#[cfg(target_arch = "wasm32")]
fn capture(event: &PointerEvent) {
    if let Some((web, slot)) = slot_of(event) {
        // A refused capture only means the drag stops at the card's edge.
        let _ = slot.set_pointer_capture(web.pointer_id());
    }
}

/// Without a browser there is no pointer to take.
#[cfg(not(target_arch = "wasm32"))]
fn capture(_event: &PointerEvent) {}

/// Without a browser there is no card to measure.
#[cfg(not(target_arch = "wasm32"))]
fn size_of(_event: &PointerEvent) -> (f64, f64) {
    (1.0, 1.0)
}

/// Whether the keyboard put the focus on the slot, where a press does so quietly.
#[cfg(target_arch = "wasm32")]
fn by_keyboard(event: &FocusEvent) -> bool {
    use dioxus::web::WebEventExt;
    use web_sys::wasm_bindgen::JsCast;

    event
        .try_as_web_event()
        .and_then(|web| web.target()?.dyn_into::<web_sys::Element>().ok())
        .is_some_and(|slot| slot.matches(":focus-visible").unwrap_or(false))
}

/// Without a browser nothing takes the focus.
#[cfg(not(target_arch = "wasm32"))]
fn by_keyboard(_event: &FocusEvent) -> bool {
    false
}

/// Whether `(x, y)` falls within a box of `size`.
fn inside((x, y): (f64, f64), (width, height): (f64, f64)) -> bool {
    (0.0..=width).contains(&x) && (0.0..=height).contains(&y)
}

/// The fan of cards. Each slot keeps its card's resting shape under the pointer,
/// so a card that rises stays lit while the pointer is where it was.
///
/// With `raised` a press opens a card in the viewer the host mounts beside it,
/// and its place stays open until the card is home. Without it the cards only
/// lift and drag.
#[component]
pub(crate) fn Hand(#[props(default)] raised: Option<Signal<Raised>>) -> Element {
    let mut lit: Signal<Option<Aim>> = use_signal(|| None);
    let mut pull: Signal<Option<Pull>> = use_signal(|| None);
    let mut focused: Signal<Option<usize>> = use_signal(|| None);
    let up = raised.and_then(|raised| raised().card());
    // The card that comes out: the one in the viewer, else the one under the
    // pointer, else the one with the keyboard's focus.
    let (over, focus) = (lit().map(|aimed| aimed.card), focused());
    let out = up.or(over).or(focus);
    let opens = raised.is_some();
    let press = move |card| {
        if let Some(mut raised) = raised {
            raised.write().press(card, hand_viewer::going_home());
        }
    };
    use_effect(|| {
        document::eval(MOTION_JS);
    });
    rsx! {
        div { class: "hand",
            for (i, card) in CARDS.iter().enumerate() {
                {
                    let held = pull().filter(|held| held.card == i);
                    let aimed = lit().filter(|aimed| aimed.card == i && up.is_none());
                    let (rx, ry) = aimed.map_or((0.0, 0.0), |aimed| aimed.tilt);
                    let (sx, sy) = aimed.map_or((50.0, 50.0), |aimed| aimed.shine);
                    // While a card is up or on its way home the hand takes presses, not drags.
                    let pulled = held.filter(|held| held.armed() && up.is_none());
                    let (dx, dy) = pulled.map_or((0.0, 0.0), |held| held.by);
                    let (px, py) = pulled.map_or((0.0, 0.0), |held| held.from);
                    let state = match (pulled, out == Some(i)) {
                        (Some(_), _) => " held",
                        (None, true) => " lit",
                        (None, false) => "",
                    };
                    let tilting = if pulled.is_none() && aimed.is_some() { " tilting" } else { "" };
                    rsx! {
                        div {
                            key: "{card.alt}",
                            class: "hand-slot{state}",
                            "data-card": "{i}",
                            role: opens.then_some("button"),
                            tabindex: opens.then_some("0"),
                            aria_label: opens.then_some(card.name),
                            style: "--place: {card.place}; --turn: {card.turn}deg; --drop: {card.drop};",
                            onpointerenter: move |event| {
                                if lights(pull(), event.pointer_type() == "touch") {
                                    let at = event.element_coordinates();
                                    lit.set(Some(aim(i, (at.x, at.y), size_of(&event))));
                                }
                            },
                            onpointerdown: move |event| {
                                let client = event.client_coordinates();
                                let primary = event.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary);
                                if let Some(next) = begin(pull(), event.pointer_id(), i, primary, (client.x, client.y)) {
                                    capture(&event);
                                    pull.set(Some(Pull {
                                        any_way: event.pointer_type() != "touch",
                                        ..next
                                    }));
                                }
                            },
                            onpointermove: move |event| {
                                if lights(pull(), event.pointer_type() == "touch") {
                                    let at = event.element_coordinates();
                                    lit.set(Some(aim(i, (at.x, at.y), size_of(&event))));
                                }
                                if pull().is_some() {
                                    let client = event.client_coordinates();
                                    let pressed = !event.held_buttons().is_empty();
                                    pull.set(follow(pull(), event.pointer_id(), (client.x, client.y), pressed));
                                }
                            },
                            onpointerup: move |event| {
                                if let Some(held) = pull().filter(|held| held.pointer == event.pointer_id()) {
                                    pull.set(end(pull(), event.pointer_id()));
                                    // Let go away from the card: no pointer is over it to leave.
                                    let at = event.element_coordinates();
                                    if !inside((at.x, at.y), size_of(&event)) {
                                        lit.set(None);
                                    }
                                    if !held.strayed {
                                        press(i);
                                    }
                                }
                            },
                            onfocus: move |event| {
                                if opens && by_keyboard(&event) {
                                    focused.set(Some(i));
                                }
                            },
                            onblur: move |_| {
                                if focused().is_some() {
                                    focused.set(None);
                                }
                            },
                            onkeydown: move |event| {
                                let key = event.key();
                                if opens && (key == Key::Enter || key == Key::Character(" ".to_owned())) {
                                    event.prevent_default();
                                    if !event.is_auto_repeating() {
                                        press(i);
                                    }
                                }
                            },
                            onpointercancel: move |event| pull.set(end(pull(), event.pointer_id())),
                            onlostpointercapture: move |event| pull.set(end(pull(), event.pointer_id())),
                            onpointerleave: move |_| {
                                if pull().is_none() {
                                    lit.set(None);
                                }
                            },
                            div {
                                class: "hand-drag",
                                style: "--dx: {dx}px; --dy: {dy}px;",
                                "data-from": "{px} {py}",
                                div { class: "hand-card",
                                    div {
                                        class: "hand-face{tilting}",
                                        style: "--rx: {rx}deg; --ry: {ry}deg; --sx: {sx}%; --sy: {sy}%;",
                                        img {
                                            src: "{card.src}",
                                            alt: "{card.alt}",
                                            draggable: false,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: (f64, f64) = (210.0, 293.0);

    #[test]
    fn a_pointer_at_the_middle_does_not_tilt() {
        assert_eq!(aim(0, (105.0, 146.5), CARD).tilt, (0.0, 0.0));
    }

    #[test]
    fn the_card_tips_toward_the_pointer_whatever_its_size() {
        let wide = aim(0, (210.0, 0.0), CARD);
        let narrow = aim(0, (150.0, 0.0), (150.0, 209.0));
        assert_eq!(wide.tilt, narrow.tilt, "the same edge asks the same tilt");
        assert!(wide.tilt.1 > 0.0 && wide.tilt.0 > 0.0);
        assert_eq!(wide.shine, (100.0, 0.0));
    }

    #[test]
    fn a_pointer_past_the_card_tilts_no_further() {
        assert_eq!(aim(0, (1050.0, -9.0), CARD), aim(0, (210.0, 0.0), CARD));
    }

    #[test]
    fn a_release_inside_the_card_keeps_it_lit() {
        assert!(inside((10.0, 20.0), CARD));
        assert!(!inside((-1.0, 20.0), CARD));
        assert!(!inside((10.0, 294.0), CARD));
    }

    #[test]
    fn only_the_primary_button_takes_hold() {
        assert!(begin(None, 1, 0, true, (3.0, 4.0)).is_some());
        assert!(
            begin(None, 1, 0, false, (3.0, 4.0)).is_none(),
            "right and middle clicks"
        );
    }

    #[test]
    fn a_second_pointer_neither_takes_nor_moves_a_held_card() {
        let held = begin(None, 1, 1, true, (10.0, 10.0));
        assert!(begin(held, 2, 0, true, (0.0, 0.0)).is_none());
        assert_eq!(follow(held, 2, (90.0, 90.0), true), held);
        assert_eq!(
            follow(held, 1, (30.0, 5.0), true).map(|pull| pull.by),
            Some((20.0, -5.0))
        );
    }

    #[test]
    fn a_move_with_nothing_pressed_ends_the_pull() {
        let held = begin(None, 1, 1, true, (10.0, 10.0));
        assert_eq!(follow(held, 1, (30.0, 5.0), false), None);
        assert_eq!(follow(None, 1, (30.0, 5.0), true), None);
    }

    #[test]
    fn only_the_holding_pointer_ends_a_pull() {
        let held = begin(None, 1, 1, true, (0.0, 0.0));
        assert_eq!(end(held, 2), held);
        assert_eq!(end(held, 1), None);
    }

    #[test]
    fn a_card_that_moved_and_came_back_was_not_pressed() {
        let held = begin(None, 1, 1, true, (0.0, 0.0));
        let still = follow(held, 1, (3.0, 2.0), true);
        assert!(still.is_some_and(|pull| !pull.strayed), "a shaky press");
        for away in [(30.0, 0.0), (0.0, 30.0)] {
            let back = follow(follow(held, 1, away, true), 1, (0.0, 0.0), true);
            assert!(back.is_some_and(|pull| pull.strayed), "{away:?}");
        }
    }

    #[test]
    fn nothing_lights_under_a_touch_or_while_a_card_is_held() {
        let held = begin(None, 1, 1, true, (0.0, 0.0));
        assert!(lights(None, false));
        assert!(!lights(None, true));
        assert!(!lights(held, false));
    }

    #[test]
    fn a_card_is_held_only_once_it_has_moved_sideways() {
        let mut held = begin(None, 1, 1, true, (0.0, 0.0)).expect("a press holds");
        assert!(!held.armed());
        held = follow(Some(held), 1, (2.0, 40.0), true).expect("still pressed");
        assert!(!held.armed(), "a vertical swipe is a scroll");
        held = follow(Some(held), 1, (ARM, 40.0), true).expect("still pressed");
        assert!(held.armed());
    }
}
