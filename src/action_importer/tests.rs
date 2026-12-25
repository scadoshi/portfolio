//! The rules hold to the app's files, and the error types to runs of the app at 40bf187 against a
//! stand-in server on this machine, with made-up settings.

use std::path::Path;
use std::process::Command;

use dioxus::fullstack::reqwest::StatusCode;

use super::client::PostError;
use super::*;

const PROCESSOR: &str = include_str!("../../tests/action_importer/processor.rs.txt");
const ERRORS: &str = include_str!("../../tests/action_importer/errors.txt");

/// Each copy with its git blob id in the app's repository at 40bf187.
const COPIES: [(&str, &str); 5] = [
    ("action.rs.txt", "e0b84065d4b93fa18f38227ef925f176993bae50"),
    (
        "action_object.rs.txt",
        "142058d94b641ce1edde00cba9d45a7d1f997ab9",
    ),
    ("file.rs.txt", "08803862933573a4b543251d79012fc4b289c5a9"),
    ("format.rs.txt", "d30341d1b67885db921ddc63e368b815452a45b8"),
    (
        "processor.rs.txt",
        "53248d9e2af833f70ec40be1fdc49e59325bd613",
    ),
];

#[test]
fn the_copies_are_the_apps_files_whole() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/action_importer");
    for (name, blob) in COPIES {
        let hash = Command::new("git")
            .args(["hash-object", "--no-filters"])
            .arg(dir.join(name))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&hash.stdout).trim(), blob, "{name}");
    }
}

/// The code without its tests, its spacing and who may see it.
fn bare(code: &str) -> String {
    let code = code.split("#[cfg(test)]").next().unwrap();
    code.replace("pub(crate) ", "")
        .replace("pub ", "")
        .split_whitespace()
        .collect()
}

/// `code` from `from` up to `to`, or to its end where there is no `to`.
fn part(code: &str, from: &str, to: &str) -> String {
    let (_, rest) = code.split_once(from).unwrap();
    let part = rest.split_once(to).map_or(rest, |(part, _)| part);
    format!("{from}{part}")
}

/// Our code without its reasons for what the demo leaves unused.
fn without_expects(code: &str) -> String {
    let code = code.replace("#[cfg_attr(\n    not(test),\n    expect(", "#[expect(");
    let mut parts = code.split("#[expect(");
    let first = parts.next().unwrap().to_string();
    let rest = parts.map(|part| part.split_once(")]\n").unwrap().1);
    first + &rest.collect::<String>()
}

#[test]
fn the_import_is_the_apps_own_rust() {
    let ours = include_str!("processor.rs");
    let ours = part(ours, "/// An action that did not get into Halo", "\0");
    // The app's file in order, without the parts that open files and add up several of them.
    let theirs: String = [
        (
            "/// An action that did not get into Halo",
            "/// A row that did not read as an action, and",
        ),
        (
            "struct TicketGroupedResult",
            "/// What a run over every file came to.",
        ),
        (
            "/// One run over a list of files.",
            "    /// Imports each `(path, file name)` in turn.",
        ),
        (
            "    /// Posts `rows` in batches, skipping",
            "/// Writes retry.csv to `log_dir`",
        ),
    ]
    .iter()
    .map(|(from, to)| part(PROCESSOR, from, to))
    .collect();
    assert_eq!(bare(&without_expects(&ours)), bare(&theirs));
}

#[test]
fn the_errors_and_the_logs_numbers_are_the_apps_own_rust() {
    let errors = |code| {
        let errors = part(code, "/// The error type of an action whose", "\0");
        bare(&without_expects(&errors))
    };
    assert_eq!(
        errors(include_str!("client.rs")),
        errors(include_str!("../../tests/action_importer/action.rs.txt"))
    );
    assert_eq!(
        bare(include_str!("format.rs")),
        bare(include_str!("../../tests/action_importer/format.rs.txt"))
    );
}

/// The error type the app's run gave its one action after `reply`.
fn error_type(reply: &str) -> &'static str {
    let run = ERRORS
        .split("\n\n")
        .find(|run| run.lines().next() == Some(reply));
    let failed = run.unwrap().lines().find(|l| l.starts_with("failed "));
    failed.unwrap().strip_prefix("failed 9001 ").unwrap()
}

#[test]
fn each_error_status_has_the_type_the_app_gave_it() {
    for status in [400, 401, 500, 502, 504] {
        let error = PostError::Rejected {
            status: StatusCode::from_u16(status).unwrap(),
            body: String::new(),
        };
        assert_eq!(error.error_type(), error_type(&status.to_string()));
    }
    let body = String::new();
    let missing = PostError::TicketNotFound { body };
    assert_eq!(missing.error_type(), error_type("404"));
}

fn actions(rows: [(u64, u32); 6]) -> Vec<ActionObject> {
    let action = |(id, ticket_id)| ActionObject {
        ticket_id,
        action_id: ActionId::new(id),
    };
    rows.map(action).to_vec()
}

#[test]
fn a_later_action_for_a_missing_ticket_is_skipped_without_a_post() {
    let rows = [(1, 7), (2, 7), (3, 8), (3, 8), (4, 7), (5, 8)];
    let import = import(&actions(rows), &[], 1, Trouble::MissingTicket(7)).unwrap();
    let posted: Vec<&[ActionId]> = import.posts.iter().map(|post| &post.ids[..]).collect();
    assert_eq!(posted, [[1], [3], [5]].map(|ids| ids.map(ActionId::new)));
    let skipped = import.stats.skipped_missing_ticket.iter();
    let skipped: Vec<ActionId> = skipped.map(|failed| failed.action.action_id()).collect();
    assert_eq!(skipped, [2, 4].map(ActionId::new));
    assert_eq!(import.stats.skipped, 3);
    assert_eq!(import.stats.unparsed, []);
}
