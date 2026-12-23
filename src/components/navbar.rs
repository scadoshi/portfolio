use dioxus::document;
use dioxus::prelude::*;
use orangui::{
    BRAND_RESET_JS, Decode, NavBar, NavCtaIcon, Replay, ThemeConfig, ThemeFollow, ThemePicker,
};

use crate::Route;
use crate::components::cta::CTAS;
use crate::components::section_menu::SectionMenu;
use crate::data::Section;

/// The whole name in block glyphs, the brand above phone widths.
const LOGO_NAME: &str = include_str!("../../assets/scotty.txt");

/// The brand on a phone, where the whole name has no room. The sheet shows one
/// of the two marks.
const LOGO_S: &str = include_str!("../../assets/s.txt");

/// The site's theme wipe, shared by everything that picks a theme: the nav's
/// picker and the phone on the orangui page. `picked` takes a pick and sweeps
/// it across the page; `shown` is what a picker shows as current meanwhile;
/// `follow` is the same wipe for a theme sheet that waits on it.
#[derive(Clone, Copy)]
pub(crate) struct ThemeWipe {
    pub picked: Signal<ThemeConfig>,
    pub shown: Signal<ThemeConfig>,
    pub follow: ThemeFollow,
}

/// Sends `true` on every Escape, for the nav to close its open menu.
const ESCAPE_JS: &str =
    "document.addEventListener('keydown', (e) => { if (e.key === 'Escape') dioxus.send(true); });";

/// The site's top bar: brand, a menu for each section, the icon pills and the theme picker.
#[component]
pub fn Navbar() -> Element {
    let ThemeWipe {
        picked: theme,
        shown,
        ..
    } = use_context();
    let mut open = use_signal(|| false);
    // Handed to ThemePicker, so Escape can close its menu too.
    let theme_open = use_signal(|| false);
    // The one section menu that is open, if any.
    let mut shown_section = use_signal(|| None::<Section>);
    // The phone menu takes the section menu inside it shut as it closes.
    use_effect(move || {
        if !open() && shown_section.peek().is_some() {
            shown_section.set(None);
        }
    });
    // Escape closes whichever menu is open, the phone menu included.
    use_effect(move || {
        spawn(async move {
            let mut keys = document::eval(ESCAPE_JS);
            while keys.recv::<bool>().await.is_ok() {
                if *open.peek() {
                    open.set(false);
                }
                if shown_section.peek().is_some() {
                    shown_section.set(None);
                }
                let mut menu = theme_open;
                if *menu.peek() {
                    menu.set(false);
                }
            }
        });
    });
    let mut replay = use_context::<Replay>().0;
    let mut hovering = use_signal(|| false);

    rsx! {
        NavBar {
            open,
            brand: rsx! {
                Link {
                    to: Route::Home {},
                    class: "nav-brand",
                    onclick: move |_| {
                        open.set(false);
                        // On the home page this runs the entrance again.
                        replay += 1;
                        spawn(async {
                            let _ = document::eval(BRAND_RESET_JS).await;
                        });
                    },
                    pre {
                        class: "nav-logo nav-logo-name",
                        onmouseenter: move |_| hovering.set(true),
                        onmouseleave: move |_| hovering.set(false),
                        Decode { text: LOGO_NAME, hover: hovering }
                    }
                    pre {
                        class: "nav-logo nav-logo-s",
                        onmouseenter: move |_| hovering.set(true),
                        onmouseleave: move |_| hovering.set(false),
                        Decode { text: LOGO_S, hover: hovering }
                    }
                }
            },
            links: rsx! {
                for section in Section::ALL {
                    li { key: "{section.name()}",
                        SectionMenu {
                            section,
                            shown: shown_section,
                            on_pick: move |()| open.set(false),
                        }
                    }
                }
                // Outbound CTAs as icon pills in palette slot 5. Hidden in
                // the collapsed panel on mobile, where the persistent copies
                // below cover them.
                for cta in CTAS {
                    li { key: "{cta.label}", class: "nav-cta-item",
                        NavCtaIcon {
                            href: cta.href,
                            label: cta.label,
                            path: cta.path,
                            onclick: move |_| open.set(false),
                        }
                    }
                }
            },
            // Mobile: the CTAs stay visible beside the hamburger instead of
            // hiding inside the collapsed panel (same trick as zite).
            persistent: rsx! {
                for cta in CTAS {
                    NavCtaIcon {
                        key: "{cta.label}",
                        href: cta.href,
                        label: cta.label,
                        path: cta.path,
                    }
                }
            },
            trailing: rsx! {
                ThemePicker { theme, shown, open: theme_open }
            },
        }
    }
}
