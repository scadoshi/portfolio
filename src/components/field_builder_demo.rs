//! The Halo Custom Field Builder page's demo: the CSV or debug mode's question, what the terminal
//! says, and the form that fills up in Halo.

use std::sync::LazyLock;

use dioxus::prelude::*;
use orangui::icons::{ARROW_DOWN, CHECK, CHEVRON_DOWN, DockIcon};

use crate::components::demo_motion::{self, CROSS};
use crate::components::demo_player::{Panel, Place, Player};
use crate::components::layers::{Fading, Laid, use_layers};
use crate::field_builder::custom_field::field_type::FieldType;
use crate::field_builder::custom_field::field_type::input_types::single_select_input_type::SingleSelectInputType;
use crate::field_builder::custom_field::field_type::input_types::text_input_type::TextInputType;
use crate::field_builder_demo::{
    self, CUT, Check, FIELDS, FieldBuilder, LINES, Mark, Printed, Prompt, ROWS, Sheet, Slot,
    Stage as Held,
};

/// When a field's label leaves its row, in milliseconds into the step: as the call's line lights.
const LEAVES_ROW: f64 = 380.0;
/// When it leaves debug mode's question, which has no second line to wait for.
const LEAVES_PROMPT: f64 = 200.0;
/// How long the label is on its way, fades included, in milliseconds.
const FLIGHT: f64 = 620.0;
/// How long after it leaves the field takes its place in the form, in milliseconds.
const LANDS: f64 = 430.0;
/// The part of the flight that each of its two fades takes.
const FADE: f64 = 0.2;
/// How many rows of the CSV a phone shows. The window's height in main.css says the same.
const PHONE_ROWS: usize = 5;
/// The most details debug mode lists for a field.
const DETAILS: usize = 5;

/// The handle at the corner of a box for longer notes.
const HANDLE: &str = "M20.35 9.85L9.85 20.35Q9 21.2 8.15 20.35Q7.3 19.5 8.15 18.65L18.65 8.15Q19.5 7.3 20.35 8.15Q21.2 9 20.35 9.85ZM20.35 15.85L15.85 20.35Q15 21.2 14.15 20.35Q13.3 19.5 14.15 18.65L18.65 14.15Q19.5 13.3 20.35 14.15Q21.2 15 20.35 15.85Z";
/// A bulleted list.
const LIST: &str = "M9 4.8H21Q22.2 4.8 22.2 6Q22.2 7.2 21 7.2H9Q7.8 7.2 7.8 6Q7.8 4.8 9 4.8ZM5.2 6Q5.2 7.5 3.7 7.5Q2.2 7.5 2.2 6Q2.2 4.5 3.7 4.5Q5.2 4.5 5.2 6ZM9 10.8H21Q22.2 10.8 22.2 12Q22.2 13.2 21 13.2H9Q7.8 13.2 7.8 12Q7.8 10.8 9 10.8ZM5.2 12Q5.2 13.5 3.7 13.5Q2.2 13.5 2.2 12Q2.2 10.5 3.7 10.5Q5.2 10.5 5.2 12ZM9 16.8H21Q22.2 16.8 22.2 18Q22.2 19.2 21 19.2H9Q7.8 19.2 7.8 18Q7.8 16.8 9 16.8ZM5.2 18Q5.2 19.5 3.7 19.5Q2.2 19.5 2.2 18Q2.2 16.5 3.7 16.5Q5.2 16.5 5.2 18Z";
/// A calendar.
const CALENDAR: &str = "M7 4.9V3Q7 1.8 8.2 1.8Q9.4 1.8 9.4 3V4.9H14.6V3Q14.6 1.8 15.8 1.8Q17 1.8 17 3V4.9H19.6Q21.4 4.9 21.4 6.7V19.6Q21.4 21.4 19.6 21.4H4.4Q2.6 21.4 2.6 19.6V6.7Q2.6 4.9 4.4 4.9ZM5 9.2V11.2H19V9.2Z";
/// A clock.
const CLOCK: &str = "M1.9 12A10.1 10.1 0 1 1 22.1 12A10.1 10.1 0 1 1 1.9 12ZM13.1 7Q13.1 5.9 12 5.9Q10.9 5.9 10.9 7V12.99L14.6 15.42Q15.52 16.02 16.12 15.1Q16.72 14.18 15.8 13.58L13.1 11.81Z";
/// A radio button's ring.
const RING: &str = "M0 12A12 12 0 1 1 24 12A12 12 0 1 1 0 12ZM3 12A9 9 0 1 0 21 12A9 9 0 1 0 3 12Z";

/// Everything the terminal shows in the demo, each once.
static OUTPUTS: LazyLock<Vec<Vec<Printed>>> = LazyLock::new(|| {
    let steps = (0..).map_while(|scene| {
        FieldBuilder::step(scene, 0)?;
        Some((0..).map_while(move |step| FieldBuilder::step(scene, step)))
    });
    let mut outputs: Vec<Vec<Printed>> = Vec::new();
    for step in steps.flatten() {
        if !outputs.contains(&step.stage.terminal) {
            outputs.push(step.stage.terminal.clone());
        }
    }
    outputs
});

/// How far a created field's label is on its way to the form.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Way {
    /// How much of the way is behind it, from 0 to 1.
    part: f64,
    /// How much of the label shows, from 0 to 1.
    shown: f64,
}

impl Way {
    /// Where the label is `since` milliseconds after it left; `None` once it is gone.
    fn at(since: f64) -> Option<Self> {
        let played = (since / FLIGHT).max(0.0);
        if played >= 1.0 {
            return None;
        }
        let part = ((played - FADE) / 2.0f64.mul_add(-FADE, 1.0)).clamp(0.0, 1.0);
        Some(Self {
            part: part * part * 2.0f64.mul_add(-part, 3.0),
            shown: (played.min(1.0 - played) / FADE).min(1.0),
        })
    }
}

/// A row of the file as it reads now, and the end it has lost.
fn row_text(sheet: Sheet, row: usize) -> (&'static str, &'static str) {
    let line = |sheet: Sheet| sheet.csv().lines().nth(row.saturating_add(1));
    let whole = line(Sheet::Shipped).unwrap_or_default();
    let kept = line(Sheet::Cut).unwrap_or(whole);
    match (sheet, whole.strip_prefix(kept)) {
        (Sheet::Cut, Some(lost)) if row == CUT => (kept, lost),
        (Sheet::Shipped, Some(rest)) => (kept, rest),
        (Sheet::Cut | Sheet::Shipped, _) => (whole, ""),
    }
}

/// How many rows are above a phone's window, with `row` near its middle.
fn rows_above(row: usize) -> usize {
    row.saturating_sub(PHONE_ROWS / 2)
        .min(ROWS.saturating_sub(PHONE_ROWS))
}

/// The CSV, a band behind the row the step is about and what the check has made of each.
#[component]
fn Csv(stage: Held, landed: bool) -> Element {
    let is_shown = stage.prompt.is_none();
    let header = stage.sheet.csv().lines().next().unwrap_or_default();
    let row = stage.row.unwrap_or_default();
    // One by one, when the whole file passes.
    let is_sweep = stage.checks.iter().all(|check| *check == Check::Passed);
    let name = FIELDS.get(row).map(|field| field.name.to_string());
    // The label comes after the row's name and a comma.
    let before = name.map_or(0, |name| name.chars().count().saturating_add(1));
    let rows = stage.checks.iter().zip(&stage.form).enumerate();
    rsx! {
           div {
               class: "fields-csv",
               class: if !is_shown { "fields-off" },
               class: if is_sweep { "fields-sweep" },
               aria_hidden: (!is_shown).then_some("true"),
               style: "--row: {row}; --above: {rows_above(row)}",
               p { class: "fields-row fields-sent",
                   span { class: "fields-number", "1" }
                   span { class: "fields-text", "{header}" }
               }
               div { class: "fields-window",
                   div { class: "fields-list",
                       div {
                           class: "fields-band",
                           class: if stage.row.is_none() { "fields-off" },
                       }
                       for (i, (check, slot)) in rows {
                           {
                               let (kept, end) = row_text(stage.sheet, i);
                               let is_cut = stage.sheet == Sheet::Cut && i == CUT;
                               let is_sent = *slot == Slot::Created
                                   && (landed || stage.created != Some(i));
                               rsx! {
                                   p {
                                       key: "{i}",
                                       class: "fields-row",
                                       class: if stage.row == Some(i) { "fields-current" },
                                       class: if is_sent { "fields-sent" },
                                       class: if is_cut { "fields-cut" },
                                       class: if *check == Check::Passed { "fields-passed" },
    class: if *check == Check::Refused { "fields-refused" },
                                       style: "--place: {i}",
                                       span { class: "fields-number", "{i.saturating_add(2)}" }
                                       span { class: "fields-text",
                                           "{kept}"
                                           span {
                                               class: "fields-end",
                                               aria_hidden: is_cut.then_some("true"),
                                               "{end}"
                                           }
                                       }
                                       span { class: "fields-marks",
                                           DockIcon { path: CHECK }
                                           DockIcon { path: CROSS }
                                       }
                                   }
                               }
                           }
                       }
                   }
                   // Where the row comes to rest, for the label to leave from.
                   if let Some(created) = stage.created.filter(|_| is_shown) {
                       From { row: created, style: "--before: {before}" }
                   }
               }
           }
       }
}

/// Where a created field's label stands before it leaves, out of sight.
#[component]
fn From(row: usize, style: String) -> Element {
    let label = field_builder_demo::label(row);
    rsx! {
        span { class: "fields-from", aria_hidden: "true", style, "{label}" }
    }
}

/// Debug mode's question about a field, with what was typed. A phone leaves out all but the
/// field's label.
#[component]
fn Question(prompt: Prompt, creates: bool) -> Element {
    let mut details = prompt.details();
    details.resize(DETAILS, String::new());
    let details = details.into_iter().enumerate();
    let is_picked = |action: &str| {
        prompt
            .choice
            .is_some_and(|choice| action.starts_with(choice))
    };
    rsx! {
        p { "{prompt.title()}" }
        p { class: "fields-wide" }
        p { class: "fields-wide", "{Prompt::DETAILS_HEADING}" }
        for (i, detail) in details {
            p { key: "{i}", class: if i > 0 { "fields-wide" },
                "{detail}"
                if i == 0 && creates {
                    From { row: prompt.field, style: "" }
                }
            }
        }
        p { class: "fields-wide", "{Prompt::ACTIONS_HEADING}" }
        for action in Prompt::ACTIONS {
            p {
                key: "{action}",
                class: "fields-action",
                class: if is_picked(action) { "fields-picked" },
                "{action}"
            }
        }
        p {
            "{Prompt::QUESTION}"
            b { class: if prompt.choice.is_none() { "fields-off" },
                "{prompt.choice.unwrap_or_default()}"
            }
        }
    }
}

/// The questions, one fading into the next.
#[component]
fn Questions(prompt: Option<Prompt>, creates: bool) -> Element {
    let same_field = |old: &Option<Prompt>, new: &Option<Prompt>| {
        old.map(|prompt| prompt.field) == new.map(|prompt| prompt.field)
    };
    rsx! {
        div { class: "fields-questions layers",
            for layer in use_layers(prompt, same_field) {
                div {
                    key: "{layer.id}",
                    class: layer.class(),
                    aria_hidden: layer.hidden(),
                    if let Some(prompt) = layer.value {
                        Question { prompt, creates: creates && !layer.leaving }
                    }
                }
            }
        }
    }
}

/// The terminal's newest output. Every output takes its room, so the panel never changes height.
#[component]
fn Terminal(now: Vec<Printed>) -> Element {
    rsx! {
        div { class: "fields-panel fields-terminal demo-laid",
            for (i, lines) in OUTPUTS.iter().enumerate() {
                span {
                    key: "{i}",
                    class: (*lines != now).then_some("demo-unsaid"),
                    aria_hidden: (*lines != now).then_some("true"),
                    for (j, line) in lines.iter().enumerate() {
                        span {
                            key: "{j}",
                            class: match line.mark {
                                Some(Mark::Check) => "fields-line fields-good",
                                Some(Mark::Cross) => "fields-line fields-bad",
                                None => "fields-line",
                            },
                            match line.mark {
                                Some(Mark::Check) => rsx! { DockIcon { path: CHECK } },
                                Some(Mark::Cross) => rsx! { DockIcon { path: CROSS } },
                                None => rsx! {},
                            }
                            "{line.text}"
                        }
                    }
                }
            }
        }
    }
}

/// A small drawing in a field, a filled outline on the 24-unit grid as the kit's icons are.
#[component]
fn Glyph(path: &'static str) -> Element {
    rsx! {
        svg { class: "fields-glyph", view_box: "0 0 24 24", "aria-hidden": "true",
            path { d: path }
        }
    }
}

/// The box a field takes its value in, by its type.
fn control(field_type: &FieldType) -> Element {
    let hint = |text: &'static str| {
        rsx! {
            div { class: "fields-box fields-far", span { class: "fields-hint", "{text}" } }
        }
    };
    let drawn = |path: &'static str| {
        rsx! {
            div { class: "fields-box fields-far", Glyph { path } }
        }
    };
    match field_type {
        FieldType::Text { input_type } => match input_type {
            TextInputType::Integer => hint("123"),
            TextInputType::Decimal | TextInputType::Money => hint("0.00"),
            TextInputType::Anything
            | TextInputType::Alphanumeric
            | TextInputType::Url
            | TextInputType::Password => hint("text"),
        },
        FieldType::Memo => drawn(HANDLE),
        FieldType::Date { .. } => drawn(CALENDAR),
        FieldType::Time => drawn(CLOCK),
        FieldType::Checkbox => rsx! {
            div { class: "fields-bare", span { class: "fields-tick" } }
        },
        FieldType::Rich => rsx! {
            div { class: "fields-box fields-tools",
                b { "B" }
                i { "I" }
                u { "U" }
                Glyph { path: LIST }
            }
        },
        FieldType::SingleSelect {
            input_type: SingleSelectInputType::Radio,
            selection_options,
        } => rsx! {
            div { class: "fields-bare",
                for option in selection_options {
                    span { key: "{option}", class: "fields-radio",
                        Glyph { path: RING }
                        "{option}"
                    }
                }
            }
        },
        FieldType::SingleSelect {
            input_type: SingleSelectInputType::Standard | SingleSelectInputType::Tree,
            selection_options,
        } => rsx! {
            div { class: "fields-box",
                span { "{selection_options.first().cloned().unwrap_or_default()}" }
                Glyph { path: CHEVRON_DOWN }
            }
        },
        FieldType::MultiSelect { selection_options } => {
            let more = selection_options.len().saturating_sub(1);
            rsx! {
                div { class: "fields-box fields-picks",
                    for option in selection_options.first() {
                        span { key: "{option}", class: "fields-pick", "{option}" }
                    }
                    if more > 0 {
                        span { class: "fields-pick", "+{more}" }
                    }
                }
            }
        }
    }
}

/// A field's place in the form. `way` is where its label is, while it is on its way there.
#[component]
fn FormSlot(row: usize, slot: Slot, way: Option<Way>) -> Element {
    let Some(field) = FIELDS.get(row) else {
        return rsx! {};
    };
    let style = way.map(|way| format!("--part: {:.4}; --shown: {:.3}", way.part, way.shown));
    rsx! {
           div {
               class: "fields-slot",
               class: if slot == Slot::Created { "fields-created" },
    class: if slot == Slot::Skipped { "fields-skipped" },
               style,
               div {
                   class: "fields-field",
                   aria_hidden: (slot != Slot::Created).then_some("true"),
                   p { "{field.label}" }
                   {control(&field.field_type)}
               }
               span {
                   class: "fields-skip",
                   aria_hidden: (slot != Slot::Skipped).then_some("true"),
                   "skipped"
               }
               if way.is_some() {
                   span {
                       class: "fields-flight",
                       aria_hidden: "true",
                       onmounted: move |event| demo_motion::aim(&event, ".fields-from", 0),
                       "{field.label}"
                   }
               }
           }
       }
}

/// The code, the file or the question, the terminal and the form, at a place.
#[component]
fn Stage(place: Place<FieldBuilder>, visit: u32) -> Element {
    let Some(step) = FieldBuilder::step(place.scene, place.step) else {
        return rsx! {};
    };
    let layers = demo_motion::use_gentle_timeline(step.stretch, visit);
    let time = layers
        .last()
        .map_or_else(|| step.stretch.to.into(), |last| last.value.time * 1000.0);
    let stage = &step.stage;
    let leaves = if stage.prompt.is_some() {
        LEAVES_PROMPT
    } else {
        LEAVES_ROW
    };
    let since = time - f64::from(step.stretch.from) - leaves;
    let landed = stage.created.is_none() || since >= LANDS;
    let way = stage.created.and_then(|_| Way::at(since));
    // The call's result is printed once it is back.
    let before = place.step.checked_sub(1);
    let before = before.and_then(|step| FieldBuilder::step(place.scene, step));
    let printed = before.filter(|_| !landed).unwrap_or(step);
    let source = if stage.prompt.is_some() {
        "Debug mode asks"
    } else {
        "source.csv"
    };

    rsx! {
        Panel { code: step.code, line: step.line(time), lines: LINES, tall: None }
        div { class: "demo-state fields",
            div { class: "fields-source",
                p { class: "demo-says demo-laid",
                    Laid { texts: FieldBuilder::words(), now: step.words }
                }
                p { class: "fields-label",
                    Fading { text: source }
                }
                div { class: "fields-panel fields-top",
                    Csv { stage: stage.clone(), landed }
                    Questions { prompt: stage.prompt, creates: stage.created.is_some() }
                }
            }
            div { class: "fields-output",
                p { class: "fields-label", "Terminal" }
                Terminal { now: printed.stage.terminal.clone() }
            }
            div { class: "fields-form",
                p { class: "fields-label fields-into",
                    DockIcon { path: ARROW_DOWN }
                    "The form in Halo"
                }
                div { class: "fields-slots",
                    for (row, slot) in stage.form.into_iter().enumerate() {
                        FormSlot {
                            key: "{row}",
                            row,
                            slot: if stage.created == Some(row) && !landed { Slot::Empty } else { slot },
                            way: way.filter(|_| stage.created == Some(row)),
                        }
                    }
                }
            }
        }
    }
}

/// How a CSV becomes a form: row by row, with a bad row, and one field at a time in debug mode.
#[component]
pub(crate) fn FieldBuilderDemo() -> Element {
    let state = use_callback(move |(place, visit): (Place<FieldBuilder>, u32)| {
        rsx! {
            Stage { place, visit }
        }
    });
    rsx! {
        Player::<FieldBuilder> { title: "From a CSV to a form", state }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::demo_player;

    #[test]
    fn stepping_back_goes_through_the_same_steps() {
        demo_player::tests::assert_back_undoes_forward::<FieldBuilder>();
    }

    #[test]
    fn the_label_is_on_its_way_until_after_its_field_lands() {
        let start = Way::at(-LEAVES_ROW).unwrap();
        assert!(start.part < f64::EPSILON && start.shown < f64::EPSILON);
        let landing = Way::at(LANDS).unwrap();
        assert!(landing.part > 0.85, "{landing:?}");
        assert_eq!(Way::at(FLIGHT), None);
    }

    #[test]
    fn only_the_cut_row_loses_its_end() {
        for row in 0..ROWS {
            let (kept, end) = row_text(Sheet::Shipped, row);
            assert_eq!(!end.is_empty(), row == CUT, "row {row}");
            let whole = Sheet::Shipped.csv().lines().nth(row + 1);
            assert_eq!(Some(format!("{kept}{end}").as_str()), whole);
        }
        assert_eq!(
            row_text(Sheet::Cut, CUT),
            ("pizzaSize,pizza size,2,0,", "\"small,medium,large\"")
        );
    }

    #[test]
    fn a_phone_keeps_the_row_in_its_window() {
        for row in 0..ROWS {
            let above = rows_above(row);
            assert!((above..above + PHONE_ROWS).contains(&row), "row {row}");
        }
    }

    #[test]
    fn the_terminal_lays_out_every_output_once() {
        assert!(OUTPUTS.iter().any(Vec::is_empty));
        for (i, output) in OUTPUTS.iter().enumerate() {
            assert_eq!(OUTPUTS.iter().position(|other| other == output), Some(i));
        }
    }
}
