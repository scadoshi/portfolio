//! A filled neutral button that leaves the page: its label, then the
//! heavy up-right arrow.

use dioxus::prelude::*;

/// The up-right arrow, round-capped to match the squircle corners. It takes
/// the surrounding text color.
#[component]
pub fn Arrow() -> Element {
    rsx! {
        svg {
            class: "arrow",
            view_box: "0 0 24 24",
            "aria-hidden": "true",
            path { d: "M5 19L17 7M7 5h12v12" }
        }
    }
}

/// An external link drawn as a filled button named `label`.
#[component]
pub fn LinkButton(href: &'static str, label: &'static str) -> Element {
    rsx! {
        a { class: "link-btn", href, "{label}" Arrow {} }
    }
}
