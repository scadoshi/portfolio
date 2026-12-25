//! The scenes of the Halo Custom Field Builder page's demo: every row of the shipped CSV made into
//! a field, a row that is refused and debug mode, beside the lines of the app that run them. What a
//! step shows comes from running the app's own rules on the CSV. The row without its choices and
//! the keys typed in debug mode are made up.

use std::sync::LazyLock;

use crate::components::demo_motion::Stretch;
use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;
use crate::field_builder::custom_field::CustomField;
use crate::field_builder::readers;
use crate::field_builder::screens::DebugAction;

/// The loop that checks every row.
static READ: Excerpt = Excerpt {
    file: "inbound/readers.rs",
    lang: "rust",
    code: "for (index, result) in reader.records().enumerate() {
    // ...
    let field = CustomField::new(
        cell(positions.name)?,
        cell(positions.label)?,
        field_type_id,
        input_type_id,
        selection_options,
    )
    .with_context(|| format!(\"row {row_index}: failed to create custom field\"))?;

    fields.push(field);
}

Ok(fields)",
};

/// The call that creates one field.
static CREATE: Excerpt = Excerpt {
    file: "outbound/field_client.rs",
    lang: "rust",
    code: "pub async fn create_field(&mut self, custom_field: &CustomField) -> anyhow::Result<()> {
    time::sleep(REQUEST_DELAY).await;
    // ...
    let response = self
        .http_client
        .post(&self.endpoint)
        .header(\"Authorization\", auth_header)
        .json(&wrapped_http_custom_field)
        .send()
        .await
        .context(\"failed to send request\")?;
    // ...
    Ok(())
}",
};

/// The rule that a type with choices has some.
static TYPE: Excerpt = Excerpt {
    file: "custom_field/field_type.rs",
    lang: "rust",
    code: "let has_options = !selection_options.is_empty();
let field_type = match field_type_id {
    // ...
}?;
match (has_options, field_type.selection_options().is_some()) {
    (true, false) => Err(ParseFieldTypeError::OptionsWithoutSelection(field_type_id)),
    (false, true) => Err(ParseFieldTypeError::SelectionWithoutOptions(field_type_id)),
    _ => Ok(field_type),
}",
};

/// Where a refused row ends the run. The two lines that print hold a mark the site never shows, so
/// both are left out.
static MAIN: Excerpt = Excerpt {
    file: "bin/main.rs",
    lang: "rust",
    code: "async fn run() -> anyhow::Result<()> {
    // ...
    let fields = readers::read_fields(Path::new(&config.source_file_name))?;
    // ...
}
// ...
async fn main() -> ExitCode {
    // ...
    if let Err(e) = run().await {
        // ...
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}",
};

/// Debug mode's loop.
static DEBUG: Excerpt = Excerpt {
    file: "inbound/screens.rs",
    lang: "rust",
    code: "for (index, field) in self.fields.iter().enumerate() {
    match self.show_field_debug_prompt(index, field)? {
        DebugAction::Process => {
            // ...
            match field_client.create_field(field).await {
                // ...
            }
        }
        DebugAction::Skip => {
            info!(\"skipping field: {}\\n\", field.label);
        }
        DebugAction::Quit => {
            info!(\"debug mode terminated by user\");
            break;
        }
    }
}",
};

/// How many lines the longest excerpt has.
pub(crate) const LINES: usize = 17;
/// How many rows the CSV has under its header.
pub(crate) const ROWS: usize = 12;
/// Which row loses its choices, counted from 0. It is on line 4 of the file.
pub(crate) const CUT: usize = 2;

/// The CSV the app ships.
const SHIPPED: &str = include_str!("../tests/field_builder/source.csv");

/// The same file without the choices of row [`CUT`].
static WITHOUT_CHOICES: LazyLock<String> =
    LazyLock::new(|| SHIPPED.replace("\"small,medium,large\"", ""));

/// The shipped CSV's fields, as the app's reader has them.
pub(crate) static FIELDS: LazyLock<Vec<CustomField>> =
    LazyLock::new(|| readers::read_fields(SHIPPED).unwrap_or_default());

/// The file a step reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sheet {
    /// `source.csv` as the app ships it.
    Shipped,
    /// The same file, with row [`CUT`] short of its choices.
    Cut,
}

impl Sheet {
    /// The file's text.
    pub(crate) fn csv(self) -> &'static str {
        match self {
            Self::Shipped => SHIPPED,
            Self::Cut => &WITHOUT_CHOICES,
        }
    }

    /// How many rows pass before one is refused, found by reading ever more of the file.
    fn passing(self) -> usize {
        let passes = |rows: &usize| {
            let lines = self.csv().split_inclusive('\n');
            let start: String = lines.take(rows.saturating_add(1)).collect();
            readers::read_fields(&start).is_ok()
        };
        (1..=ROWS).take_while(passes).count()
    }
}

/// What the check has made of a row so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Check {
    /// Not checked.
    Waiting,
    /// A field came out of it. Shown as a check icon.
    Passed,
    /// The run stopped at it. Shown as an x icon.
    Refused,
}

/// A row's place in the form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// No field.
    Empty,
    /// The row's field.
    Created,
    /// Debug mode went past it.
    Skipped,
}

/// The icon that stands for the mark a line of the terminal opens with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    /// The line reports something done.
    Check,
    /// The line reports a failure.
    Cross,
}

/// A line the app prints, without its log level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Printed {
    /// The icon in front, where the app prints a mark.
    pub mark: Option<Mark>,
    /// The rest of the line, in the app's words.
    pub text: String,
}

impl Printed {
    fn plain(text: impl Into<String>) -> Self {
        Self {
            mark: None,
            text: text.into(),
        }
    }

    fn marked(mark: Mark, text: impl Into<String>) -> Self {
        Self {
            mark: Some(mark),
            text: text.into(),
        }
    }
}

/// Debug mode's question about one field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Prompt {
    /// The field it is about, counted from 0.
    pub field: usize,
    /// What was typed, once something is.
    pub choice: Option<&'static str>,
}

impl Prompt {
    /// The heading over the actions.
    pub(crate) const ACTIONS_HEADING: &str = "available actions:";
    /// The actions, each opening with the key that picks it.
    pub(crate) const ACTIONS: [&str; 3] =
        ["1. process field", "2. skip field", "3. quit debug mode"];
    /// The line the choice is typed on.
    pub(crate) const QUESTION: &str = "enter your choice (1-3): ";
    /// The heading over the field's details.
    pub(crate) const DETAILS_HEADING: &str = "field details:";

    /// Which field of how many.
    pub(crate) fn title(self) -> String {
        format!("field {} of {}", self.field.saturating_add(1), FIELDS.len())
    }

    /// The field's details, the label first.
    pub(crate) fn details(self) -> Vec<String> {
        let Some(field) = FIELDS.get(self.field) else {
            return Vec::new();
        };
        let mut details = vec![
            format!("• label: {}", field.label),
            format!("• name: {}", field.name),
            format!("• type id: {}", field.field_type.field_type_id()),
        ];
        if let Some(input_type_id) = field.field_type.input_type_id() {
            details.push(format!("• input type id: {input_type_id}"));
        }
        if let Some(options) = field.field_type.selection_options_string() {
            details.push(format!("• options: {options}"));
        }
        details
    }
}

/// What the stage holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stage {
    /// The file being read.
    pub sheet: Sheet,
    /// The row the step is about, counted from 0.
    pub row: Option<usize>,
    /// The check's result for each row.
    pub checks: [Check; ROWS],
    /// Each row's place in the form.
    pub form: [Slot; ROWS],
    /// The field this step creates, for its way from the row to the form.
    pub created: Option<usize>,
    /// Debug mode's question. It takes the place of the file.
    pub prompt: Option<Prompt>,
    /// The newest output: one line, or the three of the summary.
    pub terminal: Vec<Printed>,
}

impl Stage {
    /// A scene's start: the shipped file, nothing checked and no field.
    const EMPTY: Self = Self {
        sheet: Sheet::Shipped,
        row: None,
        checks: [Check::Waiting; ROWS],
        form: [Slot::Empty; ROWS],
        created: None,
        prompt: None,
        terminal: Vec::new(),
    };

    fn act(&mut self, act: Act) {
        match act {
            Act::Open(sheet) => {
                self.sheet = sheet;
                self.checks = [Check::Waiting; ROWS];
            }
            Act::Read(row) => {
                self.row = Some(row);
                let before = row.min(self.sheet.passing());
                for check in self.checks.iter_mut().take(before) {
                    *check = Check::Passed;
                }
            }
            Act::Check => {
                let passing = self.sheet.passing();
                for check in self.checks.iter_mut().take(passing) {
                    *check = Check::Passed;
                }
                self.row = None;
                if let Some(check) = self.checks.get_mut(passing) {
                    *check = Check::Refused;
                    self.row = Some(passing);
                }
            }
            Act::Report => {
                self.terminal = vec![match readers::read_fields(self.sheet.csv()) {
                    Ok(fields) => Printed::marked(
                        Mark::Check,
                        format!("successfully validated {} fields", fields.len()),
                    ),
                    Err(e) => Printed::marked(Mark::Cross, format!("error: {e:#}")),
                }];
            }
            Act::Create(row) => {
                self.row = Some(row);
                self.create(row);
                self.terminal = vec![Printed::marked(
                    Mark::Check,
                    format!("field processed successfully: {}", label(row)),
                )];
            }
            Act::Ask(field) => {
                self.prompt = Some(Prompt {
                    field,
                    choice: None,
                });
            }
            Act::Type(choice) => self.answer(choice),
            Act::Total => self.total(),
        }
    }

    fn create(&mut self, row: usize) {
        self.created = Some(row);
        if let Some(slot) = self.form.get_mut(row) {
            *slot = Slot::Created;
        }
    }

    /// Does what debug mode does with a choice.
    fn answer(&mut self, choice: &'static str) {
        let Some(prompt) = &mut self.prompt else {
            return;
        };
        prompt.choice = Some(choice);
        let field = prompt.field;
        let line = match DebugAction::from_choice(choice) {
            Some(DebugAction::Process) => {
                self.create(field);
                Printed::marked(Mark::Check, "field processed successfully")
            }
            Some(DebugAction::Skip) => {
                if let Some(slot) = self.form.get_mut(field) {
                    *slot = Slot::Skipped;
                }
                Printed::plain(format!("skipping field: {}", label(field)))
            }
            Some(DebugAction::Quit) => Printed::plain("debug mode terminated by user"),
            None => Printed::plain("invalid selection. please try again."),
        };
        self.terminal = vec![line];
    }

    /// Prints the summary. No call fails in the demo.
    fn total(&mut self) {
        let created = self.form.iter().filter(|slot| **slot == Slot::Created);
        let created = created.count();
        self.terminal = vec![
            Printed::plain(format!("• Total fields processed: {created}")),
            Printed::plain(format!("• Successful imports: {created}")),
            Printed::plain("• Failed imports: 0"),
        ];
    }
}

/// The label of a row's field.
pub(crate) fn label(row: usize) -> String {
    let field = FIELDS.get(row);
    field.map_or_else(String::new, |field| field.label.to_string())
}

/// Something the app does in a step.
#[derive(Clone, Copy, Debug)]
enum Act {
    /// Another file is opened, with nothing checked.
    Open(Sheet),
    /// The check gets to this row.
    Read(usize),
    /// Every row is checked, up to one that is refused.
    Check,
    /// The check's result is printed.
    Report,
    /// A row's field is created.
    Create(usize),
    /// Debug mode asks about a field.
    Ask(usize),
    /// Its question is answered.
    Type(&'static str),
    /// The summary is printed.
    Total,
}

/// A step as it is written down.
#[derive(Debug)]
struct Beat {
    stretch: Stretch,
    words: &'static str,
    code: &'static Excerpt,
    lines: &'static [(u32, &'static str)],
    acts: &'static [Act],
}

/// One step of a scene.
#[derive(Debug)]
pub(crate) struct Step {
    /// The part of the timeline it plays.
    pub stretch: Stretch,
    /// What is said while it plays.
    pub words: &'static str,
    /// The function on show.
    pub code: &'static Excerpt,
    /// The lines that run, by how they start, each from so many milliseconds into the step.
    lines: &'static [(u32, &'static str)],
    /// What the stage holds once the step has played.
    pub stage: Stage,
}

impl Step {
    /// The index of the line that runs at `time`, in milliseconds.
    pub(crate) fn line(&self, time: f64) -> Option<usize> {
        let since = time - f64::from(self.stretch.from);
        let last = self
            .lines
            .iter()
            .rev()
            .find(|(from, _)| f64::from(*from) <= since)
            .or_else(|| self.lines.first());
        last.and_then(|(_, line)| self.code.line(line, 0))
    }
}

/// A scene: what it is called and how it goes.
#[derive(Debug)]
struct Scene {
    heading: Heading,
    beats: &'static [Beat],
}

static SCENES: [Scene; 3] = [
    Scene {
        heading: Heading {
            name: "Row by row",
            summary: "Each row of the CSV becomes one field, one API call at a time.",
        },
        beats: &[
            Beat {
                stretch: Stretch { from: 0, to: 2300 },
                words: "Each row describes one field: a name, a label, a type.",
                code: &READ,
                lines: &[(0, "let field = CustomField::new(")],
                acts: &[Act::Read(0)],
            },
            Beat {
                stretch: Stretch {
                    from: 2300,
                    to: 4600,
                },
                words: "All 12 rows are checked first.",
                code: &READ,
                lines: &[(0, "Ok(fields)")],
                acts: &[Act::Check, Act::Report],
            },
            Beat {
                stretch: Stretch {
                    from: 4600,
                    to: 7000,
                },
                words: "A text box. The first call creates it.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(0)],
            },
            Beat {
                stretch: Stretch {
                    from: 7000,
                    to: 9700,
                },
                words: "A text box for whole numbers. Calls are half a second apart.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(1)],
            },
            Beat {
                stretch: Stretch {
                    from: 9700,
                    to: 11600,
                },
                words: "A dropdown, with the choices from its row.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(2)],
            },
            Beat {
                stretch: Stretch {
                    from: 11600,
                    to: 13050,
                },
                words: "Another dropdown.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(3)],
            },
            Beat {
                stretch: Stretch {
                    from: 13050,
                    to: 14500,
                },
                words: "A list where you can pick several.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(4)],
            },
            Beat {
                stretch: Stretch {
                    from: 14500,
                    to: 15950,
                },
                words: "A checkbox.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(5)],
            },
            Beat {
                stretch: Stretch {
                    from: 15950,
                    to: 17400,
                },
                words: "A box for longer notes.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(6)],
            },
            Beat {
                stretch: Stretch {
                    from: 17400,
                    to: 18850,
                },
                words: "A box with formatting.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(7)],
            },
            Beat {
                stretch: Stretch {
                    from: 18850,
                    to: 20300,
                },
                words: "A date.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(8)],
            },
            Beat {
                stretch: Stretch {
                    from: 20300,
                    to: 21750,
                },
                words: "A time.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(9)],
            },
            Beat {
                stretch: Stretch {
                    from: 21750,
                    to: 24050,
                },
                words: "The same type as the dropdowns, drawn as radio buttons.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(10)],
            },
            Beat {
                stretch: Stretch {
                    from: 24050,
                    to: 25500,
                },
                words: "A text box for decimals.",
                code: &CREATE,
                lines: &[(0, "time::sleep"), (380, ".post(")],
                acts: &[Act::Create(11)],
            },
            Beat {
                stretch: Stretch {
                    from: 25500,
                    to: 28100,
                },
                words: "12 rows, 12 fields.",
                code: &CREATE,
                lines: &[(0, "Ok(())")],
                acts: &[Act::Total],
            },
        ],
    },
    Scene {
        heading: Heading {
            name: "A bad row",
            summary: "One bad row stops the run before any field is created.",
        },
        beats: &[
            Beat {
                stretch: Stretch {
                    from: 28100,
                    to: 30400,
                },
                words: "Row 4 has lost its choices.",
                code: &READ,
                lines: &[(0, "let field = CustomField::new(")],
                acts: &[Act::Open(Sheet::Cut), Act::Read(2)],
            },
            Beat {
                stretch: Stretch {
                    from: 30400,
                    to: 32900,
                },
                words: "A dropdown needs at least one, so the row is refused.",
                code: &TYPE,
                lines: &[(0, "(false, true)")],
                acts: &[Act::Check],
            },
            Beat {
                stretch: Stretch {
                    from: 32900,
                    to: 36300,
                },
                words: "The message gives the row and the column to fix.",
                code: &MAIN,
                lines: &[(0, "if let Err(e)")],
                acts: &[Act::Report],
            },
            Beat {
                stretch: Stretch {
                    from: 36300,
                    to: 38800,
                },
                words: "No field was created, not even from the good rows.",
                code: &MAIN,
                lines: &[(0, "return ExitCode::FAILURE")],
                acts: &[],
            },
            Beat {
                stretch: Stretch {
                    from: 38800,
                    to: 41200,
                },
                words: "With the choices back, all 12 rows pass.",
                code: &MAIN,
                lines: &[(0, "let fields")],
                acts: &[
                    Act::Open(Sheet::Shipped),
                    Act::Check,
                    Act::Report,
                    Act::Read(2),
                ],
            },
        ],
    },
    Scene {
        heading: Heading {
            name: "Debug mode",
            summary: "Process, skip or quit, one field at a time.",
        },
        beats: &[
            Beat {
                stretch: Stretch {
                    from: 41200,
                    to: 43800,
                },
                words: "Debug mode shows a field and asks before it sends.",
                code: &DEBUG,
                lines: &[(0, "match self.show_field_debug_prompt")],
                acts: &[Act::Check, Act::Report, Act::Ask(0)],
            },
            Beat {
                stretch: Stretch {
                    from: 43800,
                    to: 45700,
                },
                words: "1 creates it.",
                code: &DEBUG,
                lines: &[
                    (0, "match self.show_field_debug_prompt"),
                    (380, "match field_client.create_field"),
                ],
                acts: &[Act::Type("1")],
            },
            Beat {
                stretch: Stretch {
                    from: 45700,
                    to: 47200,
                },
                words: "Then it asks about the next one.",
                code: &DEBUG,
                lines: &[(0, "match self.show_field_debug_prompt")],
                acts: &[Act::Ask(1)],
            },
            Beat {
                stretch: Stretch {
                    from: 47200,
                    to: 49300,
                },
                words: "2 skips it, and nothing is sent.",
                code: &DEBUG,
                lines: &[(0, "info!(\"skipping")],
                acts: &[Act::Type("2")],
            },
            Beat {
                stretch: Stretch {
                    from: 49300,
                    to: 50700,
                },
                words: "The third is a dropdown.",
                code: &DEBUG,
                lines: &[(0, "match self.show_field_debug_prompt")],
                acts: &[Act::Ask(2)],
            },
            Beat {
                stretch: Stretch {
                    from: 50700,
                    to: 52500,
                },
                words: "1 creates that one too.",
                code: &DEBUG,
                lines: &[
                    (0, "match self.show_field_debug_prompt"),
                    (380, "match field_client.create_field"),
                ],
                acts: &[Act::Type("1")],
            },
            Beat {
                stretch: Stretch {
                    from: 52500,
                    to: 53900,
                },
                words: "The fourth can wait.",
                code: &DEBUG,
                lines: &[(0, "match self.show_field_debug_prompt")],
                acts: &[Act::Ask(3)],
            },
            Beat {
                stretch: Stretch {
                    from: 53900,
                    to: 55900,
                },
                words: "3 quits.",
                code: &DEBUG,
                lines: &[(0, "info!(\"debug mode terminated")],
                acts: &[Act::Type("3")],
            },
            Beat {
                stretch: Stretch {
                    from: 55900,
                    to: 58500,
                },
                words: "Two fields created, and the rest never sent.",
                code: &DEBUG,
                lines: &[(0, "break;")],
                acts: &[Act::Total],
            },
        ],
    },
];

/// Every scene's steps, each played on from the one before.
static STEPS: LazyLock<Vec<Vec<Step>>> = LazyLock::new(|| {
    let play = |scene: &Scene| {
        let mut stage = Stage::EMPTY;
        let steps = scene.beats.iter().map(|beat| {
            stage.created = None;
            for act in beat.acts {
                stage.act(*act);
            }
            Step {
                stretch: beat.stretch,
                words: beat.words,
                code: beat.code,
                lines: beat.lines,
                stage: stage.clone(),
            }
        });
        steps.collect()
    };
    SCENES.iter().map(play).collect()
});

/// The demo's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FieldBuilder {}

impl FieldBuilder {
    /// A step of a scene, each counted from 0.
    pub(crate) fn step(scene: usize, step: usize) -> Option<&'static Step> {
        STEPS.get(scene)?.get(step)
    }

    /// Everything that is said.
    pub(crate) fn words() -> Vec<String> {
        let steps = STEPS.iter().flatten();
        steps.map(|step| step.words.to_string()).collect()
    }
}

impl Script for FieldBuilder {
    /// The time picks the line.
    const PLACES_CODE: bool = true;
    const RESUMES: bool = true;

    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let step = Self::step(scene, step)?;
        let moving = step.stretch.length();
        Some(Cue {
            code: step.code,
            line: step.line(step.stretch.to.into()),
            moving,
            // The time to read it is in its stretch.
            reading: moving.saturating_sub(EASE),
        })
    }
}

#[cfg(test)]
mod tests;
