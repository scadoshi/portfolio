//! The code on show holds to the app's files, and the terminal to runs of the app at 61645cc
//! against a stand-in server on this machine, with made-up settings.

use super::*;
use crate::components::code_block;

const IMPORT: &str = include_str!("../../tests/field_builder/run_import.txt");
const BAD: &str = include_str!("../../tests/field_builder/run_bad.txt");
const DEBUGGED: &str = include_str!("../../tests/field_builder/run_debug.txt");

const SOURCES: [(&Excerpt, &str); 5] = [
    (
        &READ,
        include_str!("../../tests/field_builder/readers.rs.txt"),
    ),
    (
        &CREATE,
        include_str!("../../tests/field_builder/field_client.rs.txt"),
    ),
    (
        &TYPE,
        include_str!("../../tests/field_builder/field_type.rs.txt"),
    ),
    (&MAIN, include_str!("../../tests/field_builder/main.rs.txt")),
    (
        &DEBUG,
        include_str!("../../tests/field_builder/screens.rs.txt"),
    ),
];

/// The marks the app prints, which the site never shows.
const MARKS: [char; 2] = ['\u{2713}', '\u{2717}'];

fn steps() -> impl Iterator<Item = &'static Step> {
    STEPS.iter().flatten()
}

fn stage(scene: usize, step: usize) -> &'static Stage {
    &FieldBuilder::step(scene, step).unwrap().stage
}

/// A line the way the app prints it.
fn as_printed(line: &Printed) -> String {
    match line.mark {
        Some(Mark::Check) => format!("{} {}", MARKS[0], line.text),
        Some(Mark::Cross) => format!("{} {}", MARKS[1], line.text),
        None => line.text.clone(),
    }
}

/// Whether `quoted` is `source` with the same indent taken off every line.
fn quotes(source: &[&str], quoted: &[&str]) -> bool {
    let Some(indent) = source[0].strip_suffix(quoted[0]) else {
        return false;
    };
    indent.trim().is_empty()
        && source.iter().zip(quoted).all(|(source, quoted)| {
            source.is_empty() && quoted.is_empty() || source.strip_prefix(indent) == Some(*quoted)
        })
}

#[test]
fn every_line_on_show_is_in_the_source_it_quotes() {
    for (excerpt, source) in SOURCES {
        let source: Vec<&str> = source.lines().collect();
        let quoted: Vec<&str> = excerpt.code.lines().collect();
        let mut from = 0;
        for run in quoted.split(|line| line.trim_start().starts_with("// ...")) {
            let found = source[from..]
                .windows(run.len())
                .position(|lines| quotes(lines, run));
            let Some(found) = found else {
                panic!("not in {} in this order:\n{}", excerpt.file, run.join("\n"));
            };
            from += found + run.len();
        }
    }
}

#[test]
fn every_excerpt_is_highlighted_line_for_line_and_fits() {
    let counts = SOURCES.map(|(excerpt, _)| excerpt.code.lines().count());
    assert_eq!(counts.into_iter().max(), Some(LINES));
    for (excerpt, _) in SOURCES {
        let html = code_block::highlighted(excerpt.code).unwrap();
        assert_eq!(html.split('\n').count(), excerpt.code.lines().count());
    }
}

#[test]
fn no_mark_is_on_show() {
    let code = SOURCES.map(|(excerpt, _)| excerpt.code.to_string());
    let printed = steps().flat_map(|step| step.stage.terminal.iter().map(|line| line.text.clone()));
    for text in code.into_iter().chain(printed).chain(FieldBuilder::words()) {
        assert!(!text.contains(MARKS), "{text}");
    }
}

#[test]
fn the_steps_play_the_timeline_without_a_gap() {
    let mut end = 0;
    for step in steps() {
        assert_eq!(step.stretch.from, end, "{}", step.words);
        end = step.stretch.to;
    }
}

#[test]
fn the_lines_that_run_are_in_the_code_and_go_down_it() {
    for step in steps() {
        let find = |&(_, line): &(u32, &str)| step.code.line(line, 0).unwrap();
        let lines: Vec<usize> = step.lines.iter().map(find).collect();
        assert!(!lines.is_empty() && lines.is_sorted(), "{}", step.words);
    }
}

#[test]
fn the_terminal_prints_what_the_app_did_in_order() {
    // The bad scene's last step reads the shipped file again, which is the import's run.
    let scenes = [
        (&STEPS[0][..], IMPORT),
        (&STEPS[1][..4], BAD),
        (&STEPS[1][4..], IMPORT),
        (&STEPS[2][..], DEBUGGED),
    ];
    for (steps, run) in scenes {
        let mut lines = run.lines().map(|line| {
            let line = line.trim_start_matches(Prompt::QUESTION);
            line.trim_start_matches("[INFO] ")
        });
        let mut before: &[Printed] = &[];
        for step in steps {
            let now = &step.stage.terminal[..];
            if now == before {
                continue;
            }
            for line in now {
                let line = as_printed(line);
                assert!(lines.any(|printed| printed == line), "{line}");
            }
            before = now;
        }
    }
}

#[test]
fn row_by_row_checks_all_twelve_and_creates_each_in_turn() {
    assert_eq!(FIELDS.len(), ROWS);
    assert_eq!(stage(0, 0).row, Some(0));
    assert_eq!(stage(0, 0).checks, [Check::Waiting; ROWS]);
    assert_eq!(stage(0, 1).checks, [Check::Passed; ROWS]);
    assert_eq!(stage(0, 1).form, [Slot::Empty; ROWS]);
    for row in 0..ROWS {
        let stage = stage(0, row + 2);
        assert_eq!((stage.row, stage.created), (Some(row), Some(row)));
        let full = stage.form.iter().filter(|slot| **slot == Slot::Created);
        assert_eq!(full.count(), row + 1);
    }
    assert_eq!(STEPS[0].len(), ROWS + 3);
    assert_eq!(stage(0, ROWS + 2).created, None);
}

#[test]
fn a_row_without_its_choices_gives_the_message_and_no_field() {
    let lines = |sheet: Sheet| sheet.csv().lines().collect::<Vec<_>>();
    let (shipped, cut) = (lines(Sheet::Shipped), lines(Sheet::Cut));
    let changed: Vec<usize> = (0..shipped.len())
        .filter(|i| shipped[*i] != cut[*i])
        .collect();
    assert_eq!(changed, [CUT + 1]);
    assert_eq!(cut[CUT + 1], "pizzaSize,pizza size,2,0,");

    assert_eq!(
        stage(1, 0).checks[..3],
        [Check::Passed, Check::Passed, Check::Waiting]
    );
    let refused = &stage(1, 1).checks;
    assert_eq!(refused[..3], [Check::Passed, Check::Passed, Check::Refused]);
    assert_eq!(refused[3..], [Check::Waiting; ROWS - 3]);
    let message = "error: row 4: failed to create custom field: selection_options cannot be empty for field_type_id 2";
    for step in [2, 3] {
        assert_eq!(
            stage(1, step).terminal,
            [Printed::marked(Mark::Cross, message)]
        );
        assert_eq!(stage(1, step).row, Some(CUT));
    }
    assert_eq!(stage(1, 4).checks, [Check::Passed; ROWS]);
    for step in &STEPS[1] {
        assert_eq!(step.stage.form, [Slot::Empty; ROWS], "{}", step.words);
    }
}

#[test]
fn debug_mode_with_1_2_1_3_creates_two_and_skips_one() {
    let prompts = STEPS[2].iter().filter_map(|step| step.stage.prompt);
    let typed: Vec<&str> = prompts.clone().filter_map(|prompt| prompt.choice).collect();
    assert_eq!(
        typed,
        ["1", "2", "1", "3", "3"],
        "the summary keeps the last"
    );
    assert!(prompts.map(|prompt| prompt.field).is_sorted());

    let end = &stage(2, 8).form;
    assert_eq!(end[..3], [Slot::Created, Slot::Skipped, Slot::Created]);
    assert_eq!(end[3..], [Slot::Empty; ROWS - 3]);
}

#[test]
fn debug_mode_asks_in_the_apps_words() {
    for field in 0..4 {
        let prompt = Prompt {
            field,
            choice: None,
        };
        let title = prompt.title();
        let asked = DEBUGGED.lines().skip_while(|line| *line != title);
        let asked: Vec<&str> = asked
            .filter(|line| !line.is_empty() && !line.starts_with("==="))
            .collect();
        let mut words = vec![title.clone(), Prompt::DETAILS_HEADING.to_string()];
        words.extend(prompt.details());
        words.push(Prompt::ACTIONS_HEADING.to_string());
        words.extend(Prompt::ACTIONS.map(String::from));
        assert_eq!(asked[..words.len()], words);
        assert!(asked[words.len()].starts_with(Prompt::QUESTION));
    }
}
