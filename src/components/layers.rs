//! Keeps a replaced value on the page while it fades out, so the new one can fade in over it.

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

/// How long a replaced value stays, in milliseconds: the 180 its fade takes in main.css
/// (`.layer-out`), and a couple of frames for the fade to start and finish.
const LEAVE: u32 = 220;

/// A value on the page: the one on show, or one on its way out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Layer<T> {
    /// Its key in a list. Never reused, so a value that comes back gets a fresh element.
    pub id: u32,
    /// What it shows.
    pub value: T,
    /// Whether another value has replaced it.
    pub leaving: bool,
}

impl<T> Layer<T> {
    /// The classes that place it in its stack and fade it.
    pub(crate) fn class(&self) -> &'static str {
        if self.leaving {
            "layer layer-out"
        } else {
            "layer"
        }
    }

    /// Its `aria-hidden`: a value on its way out is no longer content.
    pub(crate) fn hidden(&self) -> Option<&'static str> {
        self.leaving.then_some("true")
    }
}

/// Shows `now` on `layers`, whose last one is always the one on show. A value that `continues` the
/// one before it takes over its layer. Any other gets a layer of its own and sends the old one
/// out; the return value is the id of the layer that leaves.
fn show<T: PartialEq>(
    layers: &mut Vec<Layer<T>>,
    now: T,
    continues: fn(&T, &T) -> bool,
) -> Option<u32> {
    let mut id = 0;
    let mut left = None;
    if let Some(last) = layers.last_mut() {
        if last.value == now || continues(&last.value, &now) {
            last.value = now;
            return None;
        }
        last.leaving = true;
        left = Some(last.id);
        id = last.id.wrapping_add(1);
    }
    layers.push(Layer {
        id,
        value: now,
        leaving: false,
    });
    left
}

/// The layers to draw for `now`, the one on show last. `continues(old, new)` says when a new value
/// only updates the element the old one has, so that element can ease by itself.
pub(crate) fn use_layers<T: Clone + PartialEq + 'static>(
    now: T,
    continues: fn(&T, &T) -> bool,
) -> Vec<Layer<T>> {
    let mut layers = use_hook(|| CopyValue::new(Vec::new()));
    let redraw = use_hook(dioxus::core::schedule_update);
    let left = show(&mut layers.write(), now, continues);
    if let Some(left) = left {
        spawn(async move {
            TimeoutFuture::new(LEAVE).await;
            layers.write().retain(|layer| layer.id != left);
            redraw();
        });
    }
    layers.read().clone()
}

/// Text that fades from one value to the next in place, with code between backticks as in [`Coded`].
#[component]
pub(crate) fn Fading(text: String) -> Element {
    rsx! {
        span { class: "layers",
            for layer in use_layers(text, PartialEq::eq) {
                span {
                    key: "{layer.id}",
                    class: layer.class(),
                    aria_hidden: layer.hidden(),
                    Coded { text: "{layer.value}" }
                }
            }
        }
    }
}

/// The one of `texts` that is `now`, laid over the rest inside a `.demo-laid`. They all take their
/// room, so its height is the tallest one's whichever is on show.
#[component]
pub(crate) fn Laid(texts: Vec<String>, now: String) -> Element {
    rsx! {
        for (i, text) in texts.iter().enumerate() {
            span {
                key: "{i}",
                class: (*text != now).then_some("demo-unsaid"),
                aria_hidden: (*text != now).then_some("true"),
                Coded { text: "{text}" }
            }
        }
    }
}

/// Text in which what stands between backticks is code.
#[component]
pub(crate) fn Coded(text: String) -> Element {
    rsx! {
        for (i, part) in text.split('`').enumerate() {
            if i % 2 == 1 {
                code { key: "{i}", "{part}" }
            } else {
                Fragment { key: "{i}", "{part}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_show(layers: &[Layer<Vec<u8>>]) -> Vec<&[u8]> {
        layers
            .iter()
            .filter(|layer| !layer.leaving)
            .map(|layer| layer.value.as_slice())
            .collect()
    }

    #[test]
    fn only_the_newest_value_is_on_show_however_fast_they_come() {
        let mut layers = Vec::new();
        for value in [vec![1], vec![2], vec![1], vec![], vec![3]] {
            show(&mut layers, value.clone(), PartialEq::eq);
            assert_eq!(on_show(&layers), [value]);
            assert!(!layers.last().unwrap().leaving);
        }
        let mut ids: Vec<u32> = layers.iter().map(|layer| layer.id).collect();
        ids.dedup();
        assert_eq!(ids, [0, 1, 2, 3, 4]);
    }

    #[test]
    fn a_value_that_continues_the_last_keeps_its_layer() {
        let grows = |old: &Vec<u8>, new: &Vec<u8>| new.starts_with(old);
        let mut layers = Vec::new();
        assert_eq!(show(&mut layers, vec![1], grows), None);
        assert_eq!(show(&mut layers, vec![1, 2], grows), None);
        assert_eq!(layers.len(), 1);
        assert_eq!(show(&mut layers, vec![2], grows), Some(0));
        assert_eq!(on_show(&layers), [[2]]);
    }
}
