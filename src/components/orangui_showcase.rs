//! Orangui's pieces, live on its own project page: a panel per component,
//! each with a line on when to use it, the piece running in the site's
//! theme, and a link to its source. The app pieces run in a phone of their
//! own ([`super::orangui_phone`]).

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use orangui::icons::ExternalArrow;
use orangui::{
    APP_CSS, ActionButton, AlertDialog, Banner, BannerStatus, Button, ButtonVariant, ChartTip,
    Chip, DiagramArrow, DiagramDefs, DiagramNode, DiagramTone, DialogAction, DialogHostView, Feed,
    GalleryFooter, GalleryFrame, HEAT_CELL, HEAT_ROWS, HeatCell, HeatGrid, HeatHit, HeatReadout,
    HintBullet, HintBullets, HintKey, HintLine, InfoButton, NavDropdown, PasswordInput, Replay,
    StatsStrip, TOAST_CSS, ThemeConfig, area, curve, display_theme_name, heat_span,
    use_dialog_host, use_heat_pick, use_overlay_back_stack,
};

use super::orangui_phone::OranguiPhone;

/// Where the source links point: orangui's default branch.
const REPO: &str = "https://github.com/scadoshi/orangui/blob/main";

/// The nav's S, the art the Decode panel resolves.
/// The orangutan, the kit's mark: a larger cut than the README's, 166
/// columns by 91 rows, so the face reads.
const ORANGUTAN: &str = include_str!("../../assets/orangutan.txt");

/// The marks the Decode panel can show: this site's S, orangui's O and
/// cairn's C.
const MARKS: [(&str, &str); 3] = [
    ("S", include_str!("../../assets/s.txt")),
    ("O", include_str!("../../assets/o.txt")),
    ("C", include_str!("../../assets/c.txt")),
];

/// Weeks on the heat grid.
const WEEKS: usize = 52;

/// Peaks lit on the heat grid.
const PEAKS: usize = 3;

/// A made-up year of days, the same on every render so the prerendered page
/// and the browser agree.
fn year_of_days() -> Vec<HeatCell> {
    let scores: Vec<u32> = (0..WEEKS * HEAT_ROWS)
        .map(|i| {
            let row = i % HEAT_ROWS;
            let column = i / HEAT_ROWS;
            // An integer hash of the index, 0..100.
            let mut x = u32::try_from(i).unwrap_or(0).wrapping_mul(0x9e37_79b1) ^ 0x5bd1_e995;
            x ^= x >> 15;
            x = x.wrapping_mul(0x2c1b_3c6d);
            x ^= x >> 12;
            let noise = x % 100;
            // Weekends run quieter, and the year swells toward the autumn.
            let weekday = if row == 0 || row == 6 { 0 } else { 15 };
            let season = u32::try_from(column.saturating_mul(20) / WEEKS).unwrap_or(0);
            noise
                .saturating_add(weekday)
                .saturating_add(season)
                .saturating_sub(30)
        })
        .collect();

    let mut ranked: Vec<usize> = (0..scores.len()).collect();
    ranked.sort_by_key(|&i| std::cmp::Reverse(scores.get(i).copied()));
    let peaks = ranked.get(..PEAKS).unwrap_or(&ranked);

    scores
        .iter()
        .enumerate()
        .map(|(i, &score)| HeatCell {
            column: i / HEAT_ROWS,
            row: i % HEAT_ROWS,
            level: match score {
                0..=9 => 0,
                10..=29 => 1,
                30..=49 => 2,
                50..=69 => 3,
                _ => 4,
            },
            peak: peaks.contains(&i),
            key: format!("d{i}"),
        })
        .collect()
}

/// A link to a file in orangui's repository, named by the file.
#[component]
pub(super) fn Source(path: &'static str) -> Element {
    let name = path.rsplit('/').next().unwrap_or(path);
    rsx! {
        a { class: "panel-action", href: "{REPO}/{path}",
            "{name}"
            ExternalArrow {}
        }
    }
}

/// The first button in an animated piece's action row: bumps that panel's own
/// count, so the piece runs its animation again and nothing else does.
#[component]
fn ReplayButton(replay: Signal<u32>) -> Element {
    rsx! {
        button { class: "panel-action", onclick: move |_| replay += 1, "Replay" }
    }
}

/// Every piece of the kit in a panel of its own, the phone for the app
/// pieces, and the dialog and banner layers they open into.
#[component]
pub fn OranguiShowcase() -> Element {
    let stack = use_overlay_back_stack();
    use_context_provider(|| stack);
    let host = use_dialog_host();
    use_context_provider(|| host);
    let banners = use_signal(Vec::<u32>::new);

    rsx! {
        // The app sheets, for the dialogs, the hints, the password field and
        // the phone. None of their class names appear elsewhere on the site.
        document::Style { {APP_CSS} }
        document::Style { {TOAST_CSS} }
        Feed {
            OrangutanShowcase {}
            PanelShowcase {}
            DropdownShowcase {}
            ButtonShowcase {}
            ChipShowcase {}
            BannerShowcase { banners }
            DialogShowcase {}
            PasswordShowcase {}
            HintShowcase {}
            StatsShowcase {}
            PaletteShowcase {}
            DecodeShowcase {}
            GalleryShowcase {}
            ChartShowcase {}
            DiagramShowcase {}
            HeatShowcase {}
            OranguiPhone {}
        }
        div { class: "banner-stack kit-banners",
            for id in banners() {
                Banner {
                    key: "{id}",
                    category: "Release",
                    status: BannerStatus::Done,
                    status_label: "Live",
                    auto_dismiss_secs: 8,
                    "This is a banner. It leaves when the bar runs out."
                }
            }
        }
        DialogHostView {}
    }
}

// == the sections ==

/// One piece of the kit as a section of the page's feed: an optional eyebrow
/// and status pill, the title, the body, then a row of actions linking the
/// source. A plain section, not the kit's `FeedSection`, so no line runs
/// between the parts: their headings and spacing part them.
#[component]
pub(super) fn KitSection(
    #[props(default)] eyebrow: Option<String>,
    #[props(default)] status_done: Option<bool>,
    #[props(default)] status_label: Option<String>,
    title: String,
    #[props(default)] actions: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        section { class: "kit-part",
            if eyebrow.is_some() || status_done.is_some() {
                div { class: "kit-part-eyebrow",
                    if let Some(eyebrow) = eyebrow {
                        span { class: "feed-eyebrow", "{eyebrow}" }
                    }
                    if let Some(done) = status_done {
                        span { class: if done { "status-tag status-done" } else { "status-tag status-doing" },
                            {status_label.unwrap_or_default()}
                        }
                    }
                }
            }
            h2 { "{title}" }
            {children}
            if let Some(actions) = actions {
                div { class: "kit-part-actions", {actions} }
            }
        }
    }
}

#[component]
fn PanelShowcase() -> Element {
    let mut saved = use_signal(|| false);
    rsx! {
        KitSection {
            eyebrow: "Eyebrow",
            status_done: saved(),
            status_label: if saved() { "Saved" } else { "Unsaved" },
            title: "Panel",
            actions: rsx! {
                button {
                    class: "panel-action",
                    disabled: !saved(),
                    onclick: move |_| saved.set(false),
                    "Undo"
                }
                button {
                    class: "panel-action",
                    disabled: saved(),
                    onclick: move |_| saved.set(true),
                    "Save"
                }
                Source { path: "src/panel.rs" }
                Source { path: "src/action_bar.rs" }
            },
            p { class: "kit-use kit-panel-copy",
                "The card everything else sits in: a title, a status pill, the body and a row of actions."
            }
        }
    }
}

#[component]
fn ButtonShowcase() -> Element {
    let mut pressed = use_signal(|| None::<&'static str>);
    rsx! {
        KitSection {
            title: "Button",
            status_done: pressed().is_some(),
            status_label: pressed().unwrap_or("None yet").to_string(),
            actions: rsx! {
                Source { path: "src/button.rs" }
                Source { path: "assets/components.css" }
            },
            p { class: "kit-use", "One button in three sizes, picked by where it sits." }
            div { class: "kit-buttons",
                p { class: "kit-label", "Full width, to finish a form" }
                Button {
                    primary: true,
                    onclick: move |_| pressed.set(Some("Sign in")),
                    "Sign in"
                }
                div { class: "kit-button-row",
                    div {
                        p { class: "kit-label", "In an action bar" }
                        Button {
                            variant: ButtonVariant::Action,
                            onclick: move |_| pressed.set(Some("Share")),
                            "Share"
                        }
                    }
                    div {
                        p { class: "kit-label", "Can't be undone" }
                        Button {
                            variant: ButtonVariant::Action,
                            danger: true,
                            onclick: move |_| pressed.set(Some("Delete")),
                            "Delete"
                        }
                    }
                    div {
                        p { class: "kit-label", "Inline, beside text" }
                        Button {
                            variant: ButtonVariant::Small,
                            onclick: move |_| pressed.set(Some("Edit")),
                            "Edit"
                        }
                    }
                    div {
                        p { class: "kit-label", "Not ready yet" }
                        Button {
                            variant: ButtonVariant::Action,
                            disabled: true,
                            onclick: |_| {},
                            "Send"
                        }
                    }
                }
            }
        }
    }
}

/// The chips' labels, and whether each starts on.
const CHIPS: [(&str, bool); 4] = [
    ("rust", true),
    ("dioxus", false),
    ("wasm", true),
    ("css", false),
];

#[component]
fn ChipShowcase() -> Element {
    let mut on = use_signal(|| CHIPS.map(|(_, selected)| selected));
    rsx! {
        KitSection {
            title: "Chip and tag",
            actions: rsx! {
                Source { path: "src/chip.rs" }
                Source { path: "assets/components.css" }
            },
            p { class: "kit-use",
                "Chips toggle filters. Tags just label things, in a palette color or an outcome color like pass or fail."
            }
            p { class: "kit-label", "Chips, tap to toggle them" }
            div { class: "kit-row",
                for (i, (label, _)) in CHIPS.into_iter().enumerate() {
                    Chip {
                        key: "{label}",
                        selected: on.read().get(i).copied().unwrap_or(false),
                        onclick: move |_| {
                            if let Some(chip) = on.write().get_mut(i) {
                                *chip = !*chip;
                            }
                        },
                        "{label}"
                    }
                }
                Chip { selected: false, disabled: true, onclick: |_| {}, "go" }
            }
            p { class: "kit-label", "Palette colors, slots 1 to 6" }
            div { class: "kit-row",
                span { class: "tag tag-p1", "backend" }
                span { class: "tag tag-p2", "frontend" }
                span { class: "tag tag-p3", "cli" }
                span { class: "tag tag-p4", "app" }
                span { class: "tag tag-p5", "docs" }
                span { class: "tag tag-p6", "infra" }
            }
            p { class: "kit-label", "Outcome colors" }
            div { class: "kit-row",
                span { class: "tag tag-success", "passed" }
                span { class: "tag tag-warning", "slow" }
                span { class: "tag tag-error", "failed" }
                span { class: "tag tag-muted", "archived" }
            }
        }
    }
}

#[component]
fn BannerShowcase(banners: Signal<Vec<u32>>) -> Element {
    let mut raised = use_signal(|| 0u32);
    rsx! {
        KitSection {
            title: "Banner",
            actions: rsx! {
                button {
                    class: "panel-action",
                    onclick: move |_| {
                        raised += 1;
                        let id = raised();
                        let mut list = banners.write();
                        list.push(id);
                        // The rest have long since left on their own.
                        if list.len() > 3 {
                            list.remove(0);
                        }
                    },
                    "Raise a banner"
                }
                Source { path: "src/banner.rs" }
                Source { path: "assets/components.css" }
            },
            p { class: "kit-use",
                "For news like a release. It counts down and leaves on its own, or you close it."
            }
            p { class: "kit-note", "It rises at the bottom left of the window." }
        }
    }
}

/// The dropdown's rows.
const SECTIONS: [&str; 4] = ["Products", "Systems", "Tooling", "Experiments"];

#[component]
fn DropdownShowcase() -> Element {
    let menus = [
        use_signal(|| false),
        use_signal(|| false),
        use_signal(|| false),
    ];
    // One menu at a time, as in the nav: whichever opened last closes the rest.
    let mut last_opened = use_signal(|| None::<usize>);
    use_effect(move || {
        let opened: Vec<usize> = menus
            .iter()
            .enumerate()
            .filter(|(_, menu)| menu())
            .map(|(i, _)| i)
            .collect();
        let previous = *last_opened.peek();
        if let Some(&newest) = opened.iter().find(|&&i| Some(i) != previous) {
            for (i, mut menu) in menus.into_iter().enumerate() {
                if i != newest && *menu.peek() {
                    menu.set(false);
                }
            }
            last_opened.set(Some(newest));
        } else if opened.is_empty() && previous.is_some() {
            last_opened.set(None);
        }
    });
    let [sections, sort, view] = menus;
    rsx! {
        KitSection {
            title: "NavDropdown",
            actions: rsx! {
                Source { path: "src/nav_dropdown.rs" }
                Source { path: "assets/components.css" }
            },
            p { class: "kit-use",
                "A menu behind a nav pill, like the ones up top. Open one, then another, to see how they hand off."
            }
            div { class: "kit-dropdown kit-row",
                DemoDropdown { open: sections, label: "Sections", items: &SECTIONS }
                DemoDropdown { open: sort, label: "Sort", items: &["Newest", "Oldest", "Name"] }
                DemoDropdown { open: view, label: "View", items: &["List", "Grid", "Compact"] }
            }
        }
    }
}

/// One dropdown of the demo row, with its own pick.
#[component]
fn DemoDropdown(
    open: Signal<bool>,
    label: &'static str,
    items: &'static [&'static str],
) -> Element {
    let mut open = open;
    let mut picked = use_signal(|| None::<&'static str>);
    rsx! {
        NavDropdown { open, label: picked().unwrap_or(label).to_string(),
            for name in items.iter().copied() {
                button {
                    key: "{name}",
                    class: if picked() == Some(name) { "nav-dropdown-item active" } else { "nav-dropdown-item" },
                    onclick: move |_| {
                        picked.set(Some(name));
                        open.set(false);
                    },
                    "{name}"
                }
            }
        }
    }
}

#[component]
fn DialogShowcase() -> Element {
    let mut confirm_open = use_signal(|| false);
    let mut name_open = use_signal(|| false);
    let mut name = use_signal(String::new);
    let mut outcome = use_signal(|| None::<String>);
    let blank = use_memo(move || name().trim().is_empty());
    let delete = use_callback(move |()| outcome.set(Some("Deleted it.".to_string())));
    let save = ActionButton::new("Save")
        .disabled(blank)
        .busy("Saving...", move || async move {
            TimeoutFuture::new(1200).await;
            outcome.set(Some(format!("Created {}.", name.peek().trim())));
            true
        });

    rsx! {
        KitSection {
            title: "AlertDialog",
            actions: rsx! {
                button {
                    class: "panel-action btn-danger",
                    onclick: move |_| confirm_open.set(true),
                    "Delete something"
                }
                button {
                    class: "panel-action",
                    onclick: move |_| {
                        name.set(String::new());
                        name_open.set(true);
                    },
                    "Create something"
                }
                Source { path: "src/alert_dialog.rs" }
                Source { path: "assets/app.css" }
            },
            p { class: "kit-use",
                "A question you have to answer before doing anything else."
            }
            if let Some(outcome) = outcome() {
                p { class: "kit-note", "{outcome}" }
            }
            AlertDialog {
                open: confirm_open,
                title: "Delete something?",
                actions: vec![
                    DialogAction::Dismiss("Cancel".to_string()),
                    DialogAction::Confirm {
                        label: "Delete".to_string(),
                        danger: true,
                        on_confirm: delete,
                    },
                ],
                "It goes for good. There is no undo."
            }
            AlertDialog {
                open: name_open,
                title: "Create something",
                actions: vec![DialogAction::Dismiss("Cancel".to_string()), save.into()],
                input {
                    class: "input kit-dialog-input",
                    placeholder: "A name",
                    value: "{name}",
                    oninput: move |event| name.set(event.value()),
                }
            }
        }
    }
}

#[component]
fn PasswordShowcase() -> Element {
    let value = use_signal(|| "orangutan".to_string());
    rsx! {
        KitSection {
            title: "PasswordInput",
            actions: rsx! {
                Source { path: "src/password_input.rs" }
                Source { path: "assets/components.css" }
            },
            p { class: "kit-use",
                "A password field with Show, so you can check what you typed."
            }
            label { class: "kit-label", r#for: "kit-password", "Password" }
            PasswordInput {
                value,
                id: "kit-password".to_string(),
                class: "input".to_string(),
                placeholder: "Password".to_string(),
            }
        }
    }
}

#[component]
fn HintShowcase() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        KitSection {
            title: "InfoButton and HintKey",
            actions: rsx! {
                Source { path: "src/hint.rs" }
                Source { path: "assets/components.css" }
            },
            p { class: "kit-use",
                "Inline help. Tap the ? for a hint; HintKey draws the button it's talking about."
            }
            p { class: "kit-hint-line",
                "Tap "
                HintKey { "Save" }
                " to keep a theme, or "
                HintKey { "Back" }
                " to drop it"
                InfoButton { onclick: move |_| open.set(true) }
            }
            AlertDialog {
                open,
                title: "Picking a theme",
                actions: vec![DialogAction::Dismiss("Got it".to_string())],
                HintLine { "A pick shows at once, before you keep it." }
                HintBullets {
                    HintBullet {
                        HintKey { "Save" }
                        " keeps it."
                    }
                    HintBullet {
                        HintKey { "Back" }
                        " puts the old one back."
                    }
                }
            }
        }
    }
}

#[component]
fn StatsShowcase() -> Element {
    // Its own replay counter, so the button reruns these figures and nothing
    // else on the page.
    let replay = use_signal(|| 0u32);
    use_context_provider(|| Replay(replay));
    rsx! {
        KitSection {
            title: "StatsStrip",
            actions: rsx! {
                ReplayButton { replay }
                Source { path: "src/stats_strip.rs" }
                Source { path: "src/entrance.rs" }
            },
            p { class: "kit-use",
                "Headline numbers that count up as they load."
            }
            StatsStrip {
                figures: vec![(u64::try_from(orangui::ALLOWED_THEMES.len()).ok(), "themes"), (Some(6), "palette slots"), (Some(3), "hosts")],
            }
        }
    }
}

#[component]
fn PaletteShowcase() -> Element {
    let theme = use_context::<Signal<ThemeConfig>>();
    let theme = theme.read();
    let name = display_theme_name(&theme.name);
    let mode = if theme.is_dark { "dark" } else { "light" };
    rsx! {
        KitSection {
            title: "Theme palette",
            actions: rsx! {
                Source { path: "assets/themes.css" }
                Source { path: "orangui-core/src/theme.rs" }
            },
            p { class: "kit-use",
                "Six slots in every theme, for color that means nothing: tags, chart lines, chips. Cool and warm take turns."
            }
            div { class: "kit-swatches",
                for slot in 1..=6 {
                    span {
                        key: "{slot}",
                        class: "kit-swatch",
                        style: "background: var(--palette-{slot})",
                        "{slot}"
                    }
                }
            }
            p { class: "kit-note", "Showing {name}, {mode}." }
        }
    }
}

/// The orangutan in a band of its own under the goal, cropped to the face
/// and shown as it is: at this size a decode would be noise for most of a
/// second, so there is no Replay.
#[component]
fn OrangutanShowcase() -> Element {
    rsx! {
        KitSection {
            title: "The orangutan",
            actions: rsx! {
                Source { path: "README.md" }
            },
            // A window onto the art, cropped to the face; the rest runs off
            // the panel's edges.
            div { class: "orangutan-frame",
                pre { class: "orangutan-art", "aria-label": "An orangutan in ASCII art", "{ORANGUTAN}" }
            }
        }
    }
}

#[component]
fn DecodeShowcase() -> Element {
    let replay = use_signal(|| 0u32);
    use_context_provider(|| Replay(replay));
    let mut hovering = use_signal(|| false);
    let mut mark = use_signal(|| 0usize);
    let (name, art) = MARKS.get(mark()).copied().unwrap_or(MARKS[0]);
    rsx! {
        KitSection {
            title: "Decode",
            actions: rsx! {
                ReplayButton { replay }
                for (i, (label, _)) in MARKS.into_iter().enumerate() {
                    Chip {
                        key: "{label}",
                        selected: mark() == i,
                        onclick: move |_| mark.set(i),
                        "{label}"
                    }
                }
                Source { path: "src/entrance.rs" }
            },
            p { class: "kit-use",
                "Block art that builds left to right, like the S in the nav: a wave of noise draws the shape, then the letter decodes behind it. Pick one to watch, and hover to make it shimmer."
            }
            div { class: "kit-decode",
                // Keyed on the mark, so a pick mounts it fresh and it decodes.
                for (name, art) in [(name, art)] {
                    pre {
                        key: "{name}",
                        class: "kit-decode-art",
                        "aria-label": "The {name} logo",
                        onmouseenter: move |_| hovering.set(true),
                        onmouseleave: move |_| hovering.set(false),
                        orangui::Decode { text: art, hover: hovering }
                    }
                }
            }
        }
    }
}

/// The gallery's slides: a host of the kit and what it is.
const SLIDES: [(&str, &str); 3] = [
    ("Zwipe", "The app and zwipe.net"),
    ("Portfolio", "This site"),
    ("Cairn", "A counter app"),
];

#[component]
fn GalleryShowcase() -> Element {
    let index = use_signal(|| 0usize);
    let total = SLIDES.len();
    let (name, line) = SLIDES.get(index()).copied().unwrap_or(("", ""));
    rsx! {
        KitSection {
            title: "GalleryFrame",
            actions: rsx! {
                Source { path: "src/gallery.rs" }
                Source { path: "assets/site.css" }
            },
            p { class: "kit-use",
                "One item at a time, with arrows and a counter. This site's demo videos use it."
            }
            GalleryFrame { index, total, noun: "host", class: "kit-slides".to_string(),
                div { key: "{index()}", class: "kit-slide tag tag-p{index() + 1}",
                    span { class: "kit-slide-name", "{name}" }
                    span { "{line}" }
                }
            }
            GalleryFooter {
                index: index(),
                total,
                caption: "The three hosts that run Orangui".to_string(),
            }
        }
    }
}

/// Twelve made-up months for the line chart.
const MONTHS: [(&str, u32); 12] = [
    ("Jan", 12),
    ("Feb", 18),
    ("Mar", 15),
    ("Apr", 27),
    ("May", 22),
    ("Jun", 31),
    ("Jul", 29),
    ("Aug", 40),
    ("Sep", 36),
    ("Oct", 48),
    ("Nov", 44),
    ("Dec", 57),
];
/// The chart's viewBox. The plot draws at exactly this many CSS pixels
/// (`.kit-plot` is 40rem), so its 12px labels draw at 12px.
const CHART_W: f64 = 640.0;
const CHART_H: f64 = 260.0;
const CHART_LEFT: f64 = 30.0;
const CHART_RIGHT: f64 = 12.0;
const CHART_TOP: f64 = 12.0;
const CHART_BOTTOM: f64 = 26.0;
const CHART_MAX: u32 = 60;

/// A small count as a coordinate.
fn px(n: u32) -> f64 {
    f64::from(n)
}

#[component]
fn ChartShowcase() -> Element {
    let mut tip = use_signal(|| None::<(String, f64, f64)>);
    let replay = use_signal(|| 0u32);
    let last = u32::try_from(MONTHS.len().saturating_sub(1)).unwrap_or(1);
    let span_x = CHART_W - CHART_LEFT - CHART_RIGHT;
    let span_y = CHART_H - CHART_TOP - CHART_BOTTOM;
    let baseline = CHART_H - CHART_BOTTOM;
    let points: Vec<(f64, f64)> = MONTHS
        .iter()
        .zip(0u32..)
        .map(|((_, n), i)| {
            (
                CHART_LEFT + span_x * px(i) / px(last),
                baseline - span_y * px(*n) / px(CHART_MAX),
            )
        })
        .collect();
    let slot = span_x / px(last);
    rsx! {
        KitSection {
            title: "ChartTip",
            actions: rsx! {
                ReplayButton { replay }
                Source { path: "orangui-core/src/chart_math.rs" }
                Source { path: "src/chart_tip.rs" }
            },
            p { class: "kit-use",
                "A value over time. The line never overshoots a point, and hovering names the month."
            }
            div { class: "chart-scroll",
                div { class: "kit-plot", onmouseleave: move |_| tip.set(None),
                    // Keyed on the panel's replay count: a new key, a new SVG,
                    // and the line draws again.
                    for run in [replay()] {
                    svg {
                        key: "run{run}",
                        class: "commits-chart",
                        view_box: "0 0 {CHART_W} {CHART_H}",
                        role: "img",
                        "aria-label": "A made-up year that climbs from 12 a month in January to 57 in December",
                        for tick in [0, CHART_MAX / 2, CHART_MAX] {
                            {
                                let y = baseline - span_y * px(tick) / px(CHART_MAX);
                                rsx! {
                                    g { key: "t{tick}",
                                        line { class: "commits-grid", x1: "{CHART_LEFT}", y1: "{y}", x2: "{CHART_W - CHART_RIGHT}", y2: "{y}" }
                                        text { class: "commits-tick", x: "{CHART_LEFT - 6.0}", y: "{y + 4.0}", text_anchor: "end", "{tick}" }
                                    }
                                }
                            }
                        }
                        for ((x , _) , (month , _)) in points.iter().zip(MONTHS) {
                            text {
                                key: "l{month}",
                                class: "commits-tick",
                                x: "{x}",
                                y: "{baseline + 16.0}",
                                text_anchor: "middle",
                                "{month}"
                            }
                        }
                        path { class: "commits-area", d: "{area(&points, baseline)}" }
                        path { class: "commits-line chart-line", d: "{curve(&points)}", path_length: "1" }
                        for (& (x , y) , (month , n)) in points.iter().zip(MONTHS) {
                            {
                                let text = format!("{n} in {month}");
                                let tap = text.clone();
                                let (left, top) = (x / CHART_W * 100.0, y / CHART_H * 100.0);
                                rsx! {
                                    g { key: "m{month}",
                                        rect {
                                            class: "commits-hit",
                                            x: "{x - slot / 2.0}",
                                            y: "{CHART_TOP}",
                                            width: "{slot}",
                                            height: "{span_y}",
                                            onmouseenter: move |_| tip.set(Some((text.clone(), left, top))),
                                            onclick: move |_| tip.set(Some((tap.clone(), left, top))),
                                        }
                                        circle { class: "commits-dot kit-dot", cx: "{x}", cy: "{y}", r: "3" }
                                    }
                                }
                            }
                        }
                    }
                    }
                    if let Some((text, left, top)) = tip() {
                        ChartTip { text, left, top, class: "tag tag-p1" }
                    }
                }
            }
        }
    }
}

#[component]
fn DiagramShowcase() -> Element {
    rsx! {
        KitSection {
            title: "Diagram",
            actions: rsx! {
                Source { path: "src/diagram.rs" }
                Source { path: "assets/components.css" }
            },
            p { class: "kit-use",
                "Boxes and arrows drawn as SVG, so the text is real text and the colors follow the theme."
            }
            div { class: "diagram-scroll kit-diagram",
                svg {
                    class: "diagram",
                    view_box: "0 0 520 200",
                    role: "img",
                    "aria-label": "Zwipe, Portfolio and Cairn each pin a commit of Orangui",
                    DiagramDefs {}
                    DiagramNode { x: 10.0, y: 74.0, title: "Orangui", sub: "the kit", tone: DiagramTone::Primary }
                    DiagramNode { x: 360.0, y: 4.0, title: "Zwipe", sub: "app and site", tone: DiagramTone::Secondary }
                    DiagramNode { x: 360.0, y: 74.0, title: "Portfolio", sub: "this site", tone: DiagramTone::Tertiary }
                    DiagramNode { x: 360.0, y: 144.0, title: "Cairn", sub: "counter app", tone: DiagramTone::Success }
                    DiagramArrow { x1: 358.0, y1: 30.0, x2: 162.0, y2: 92.0 }
                    DiagramArrow { x1: 358.0, y1: 100.0, x2: 162.0, y2: 100.0, label: "pins a commit" }
                    DiagramArrow { x1: 358.0, y1: 170.0, x2: 162.0, y2: 108.0 }
                }
            }
        }
    }
}

/// How each heat level reads in the chip and the readout, quietest first.
const BUSY: [&str; 5] = ["Nothing", "A little", "Some", "A lot", "Flat out"];

/// The weekday of a heat grid row, Sunday first.
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

#[component]
fn HeatShowcase() -> Element {
    let cells = use_hook(year_of_days);
    let mut tip = use_signal(|| None::<(String, f64, f64)>);
    let pick = use_heat_pick();
    let replay = use_signal(|| 0u32);
    let width = heat_span(WEEKS);
    let height = heat_span(HEAT_ROWS);
    let mut place = {
        let cells = cells.clone();
        move |hit: HeatHit| {
            let cell = cells.get(hit.index)?;
            let day = WEEKDAYS.get(cell.row).copied().unwrap_or("");
            let busy = BUSY.get(usize::from(cell.level)).copied().unwrap_or("");
            let week = format!("Week {}", cell.column.saturating_add(1));
            let text = format!("{week}, {day}: {}", busy.to_lowercase());
            let left = (hit.x + HEAT_CELL / 2.0) / width * 100.0;
            let top = hit.y / height * 100.0;
            tip.set(Some((text, left, top)));
            Some(vec![week, day.to_string(), busy.to_string()])
        }
    };
    let enter = place.clone();
    let tap = move |hit: HeatHit| {
        if let Some(tags) = place(hit) {
            pick.show(tags);
        }
    };
    let rest = vec![
        "A made-up year".to_string(),
        format!("{WEEKS} weeks"),
        format!("{PEAKS} peaks"),
    ];
    rsx! {
        KitSection {
            title: "HeatGrid and HeatReadout",
            actions: rsx! {
                ReplayButton { replay }
                Source { path: "src/heat_grid.rs" }
                Source { path: "src/heat_readout.rs" }
                Source { path: "assets/components.css" }
            },
            p { class: "kit-use",
                "A year, one cell a day, darker when busier. The three busiest days glow. The tags underneath sum it up; on a phone, a tapped day's tags take their place for a few seconds."
            }
            div { class: "chart-scroll kit-heat",
                div { class: "kit-heat-plot", onmouseleave: move |_| tip.set(None),
                    // Keyed on the panel's replay count: a new SVG, and the
                    // cells sweep in again.
                    for run in [replay()] {
                    svg {
                        key: "run{run}",
                        class: "heat-grid",
                        view_box: "0 0 {width} {height}",
                        role: "img",
                        "aria-label": "A made-up year of days, shaded by how busy each was",
                        HeatGrid {
                            cells: cells.clone(),
                            left: 0.0,
                            top: 0.0,
                            on_enter: {
                                let mut enter = enter.clone();
                                move |hit| {
                                    enter(hit);
                                }
                            },
                            on_tap: tap.clone(),
                        }
                    }
                    }
                    if let Some((text, left, top)) = tip() {
                        ChartTip { text, left, top, class: "tag tag-p5 heat-float" }
                    }
                }
            }
            HeatReadout { rest, pick }
        }
    }
}

#[cfg(test)]
mod tests {
    /// Every `Source { path: "..." }` path on the kit's page.
    fn source_paths() -> Vec<&'static str> {
        include_str!("orangui_showcase.rs")
            .split("path: \"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect()
    }

    #[test]
    fn source_links_point_to_whole_files() {
        let paths = source_paths();
        assert!(!paths.is_empty(), "found no source links");
        let anchored: Vec<&str> = paths.into_iter().filter(|p| p.contains('#')).collect();
        assert!(
            anchored.is_empty(),
            "source links with anchors: {anchored:?}"
        );
    }
}
