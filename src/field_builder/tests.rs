//! The rules hold to the app's files, and what they make of its CSV to what its own reader made.

use std::path::Path;
use std::process::Command;

use super::custom_field::CustomField;
use super::readers;
use super::screens::DebugAction;

const SOURCE: &str = include_str!("../../tests/field_builder/source.csv");
const SCREENS: &str = include_str!("../../tests/field_builder/screens.rs.txt");

/// Each copy with its git blob id in the app's repository at 61645cc.
const COPIES: [(&str, &str); 12] = [
    (
        "custom_field.rs.txt",
        "41ad91e2babc24834f0380f29dc7db3da28496ea",
    ),
    (
        "date_input_type.rs.txt",
        "cb378e59fbc0410b9664076bae64e3bd2187024b",
    ),
    (
        "field_client.rs.txt",
        "56e064a1d84f885a30e5bb98fc647df3f9ec912e",
    ),
    (
        "field_type.rs.txt",
        "32e67ffb7efd7434f03f2adf71563bc3d996384d",
    ),
    ("label.rs.txt", "9efea8ed5d29cec2283ed5f8774cf3782d34208c"),
    ("main.rs.txt", "4da92302c3d3961d00e8a6587d5c76c7314dcbaf"),
    ("name.rs.txt", "881d35232ad44ee745a3eb10e2c9ea932daf2dbd"),
    ("readers.rs.txt", "ca9d29279c4eb319a8451a32d3dfa383f533803a"),
    ("screens.rs.txt", "9f85ad24c6639db47138c0eedb9e43bbe84e5ebe"),
    (
        "single_select_input_type.rs.txt",
        "6ceb6d7767bc6ca277b09ad5e3d6875b06372991",
    ),
    ("source.csv", "5f90ac36e398814e3b12af8c43e3f91120744b05"),
    (
        "text_input_type.rs.txt",
        "a169016ab51a2f6116dbfbf2dba5cbbeed8945a8",
    ),
];

#[test]
fn the_copies_are_the_apps_files_whole() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/field_builder");
    for (name, blob) in COPIES {
        let hash = Command::new("git")
            .args(["hash-object", "--no-filters"])
            .arg(dir.join(name))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&hash.stdout).trim(), blob, "{name}");
    }
}

/// The code without its tests, its spacing, who may see it and where its modules are.
fn bare(code: &str) -> String {
    let code = code.split("#[cfg(test)]").next().unwrap();
    code.replace("pub(crate) ", "")
        .replace("pub ", "")
        .replace("crate::domain::models::", "crate::field_builder::")
        .split_whitespace()
        .collect()
}

#[test]
fn the_field_rules_are_the_apps_own_rust() {
    for (ours, theirs) in [
        (
            include_str!("custom_field.rs"),
            include_str!("../../tests/field_builder/custom_field.rs.txt"),
        ),
        (
            include_str!("custom_field/label.rs"),
            include_str!("../../tests/field_builder/label.rs.txt"),
        ),
        (
            include_str!("custom_field/name.rs"),
            include_str!("../../tests/field_builder/name.rs.txt"),
        ),
        (
            include_str!("custom_field/field_type.rs"),
            include_str!("../../tests/field_builder/field_type.rs.txt"),
        ),
        (
            include_str!("custom_field/field_type/input_types/date_input_type.rs"),
            include_str!("../../tests/field_builder/date_input_type.rs.txt"),
        ),
        (
            include_str!("custom_field/field_type/input_types/single_select_input_type.rs"),
            include_str!("../../tests/field_builder/single_select_input_type.rs.txt"),
        ),
        (
            include_str!("custom_field/field_type/input_types/text_input_type.rs"),
            include_str!("../../tests/field_builder/text_input_type.rs.txt"),
        ),
    ] {
        assert_eq!(bare(ours), bare(theirs));
    }
}

#[test]
fn the_row_check_is_the_apps_from_the_cells_on() {
    let ours = include_str!("readers.rs");
    let theirs = include_str!("../../tests/field_builder/readers.rs.txt");
    let part = |code: &str, from: &str, to: &str| {
        let (_, rest) = code.split_once(from).unwrap();
        let (part, _) = rest.split_once(to).unwrap();
        bare(part)
    };
    for (from, to) in [
        ("#[derive(Debug)]\nstruct FieldPositions", "\n}\n"),
        ("fn column_positions", "\n}\n"),
        ("        let cell = |index|", "\n}\n"),
        ("fn column(", "\n}\n"),
    ] {
        assert_eq!(part(ours, from, to), part(theirs, from, to), "{from}");
    }
}

#[test]
fn the_shipped_rows_come_out_as_the_apps_reader_has_them() {
    let fields = readers::read_fields(SOURCE).unwrap();
    let ours: Vec<String> = fields.iter().map(|field| format!("{field:?}")).collect();
    let theirs = include_str!("../../tests/field_builder/fields.txt");
    assert_eq!(ours, theirs.lines().collect::<Vec<_>>());
}

#[test]
fn each_choice_is_the_one_the_app_reads() {
    for choice in ["1", "2", "3"] {
        let action = DebugAction::from_choice(choice).unwrap();
        let arm = format!("\"{choice}\" => return Ok(DebugAction::{action:?}),");
        assert!(SCREENS.contains(&arm), "{arm}");
    }
    assert_eq!(DebugAction::from_choice("4"), None);
}

#[test]
fn a_bad_cell_is_reported_with_its_line_and_column() {
    let refused = |row: &str| {
        let csv = format!(
            "name,label,field_type_id,input_type_id,selection_options\nfine,fine,0,0,\n{row}\n"
        );
        format!("{:#}", readers::read_fields(&csv).unwrap_err())
    };
    let nine = "row 3: failed to create custom field: field_type_id 9 is not a field type";
    assert_eq!(refused("bad,bad,9,0,"), nine);
    assert!(refused("bad,bad,nine,0,").starts_with("row 3: invalid field_type_id value"));
    assert!(refused("two words,bad,0,0,").contains("name can only hold ASCII"));
    assert!(refused("bad,,0,0,").contains("label cannot be empty"));
    assert_eq!(refused("bad,bad,0,0"), "row 3: no column 5 in a row of 4");
    assert!(CustomField::new("size", "size", 2, None, Some("a,,b".to_string())).is_err());
}
