//! Reads custom fields from the text of a CSV file. The checks are the app's; the records come from
//! [`csv`] where the app has its csv crate read the file.

use anyhow::{Context, anyhow};

use crate::field_builder::csv::{self, StringRecord};
use crate::field_builder::custom_field::CustomField;

#[derive(Debug)]
struct FieldPositions {
    name: usize,
    label: usize,
    field_type_id: usize,
    input_type_id: usize,
    selection_options: usize,
}

fn column_positions(headers: &StringRecord) -> anyhow::Result<FieldPositions> {
    Ok(FieldPositions {
        name: headers
            .iter()
            .position(|h| h == "name")
            .ok_or_else(|| anyhow!("missing 'name' column"))?,

        label: headers
            .iter()
            .position(|h| h == "label")
            .ok_or_else(|| anyhow!("missing 'label' column"))?,

        field_type_id: headers
            .iter()
            .position(|h| h == "field_type_id")
            .ok_or_else(|| anyhow!("missing 'field_type_id' column"))?,

        input_type_id: headers
            .iter()
            .position(|h| h == "input_type_id")
            .ok_or_else(|| anyhow!("missing 'input_type_id' column"))?,

        selection_options: headers
            .iter()
            .position(|h| h == "selection_options")
            .ok_or_else(|| anyhow!("missing 'selection_options' column"))?,
    })
}

/// Reads every row of `source` into a field. Columns are found by header, so their order doesn't
/// matter.
///
/// # Errors
///
/// Fails when a column is missing or a row is invalid. A row's error starts with its line in the
/// file.
pub(crate) fn read_fields(source: &str) -> anyhow::Result<Vec<CustomField>> {
    let mut fields = Vec::new();
    let mut records = csv::records(source);

    let headers = records.next().unwrap_or_default();
    let positions = column_positions(&headers)?;

    for row_data in records {
        let row_index = row_data.line();
        let cell = |index| column(&row_data, index).with_context(|| format!("row {row_index}"));

        let field_type_id: u8 = cell(positions.field_type_id)?
            .parse()
            .with_context(|| format!("row {row_index}: invalid field_type_id value"))?;

        let input_type_id = cell(positions.input_type_id)?;
        let input_type_id: Option<u8> = if input_type_id.trim().is_empty() {
            None
        } else {
            Some(
                input_type_id
                    .parse()
                    .with_context(|| format!("row {row_index}: invalid input_type_id value"))?,
            )
        };

        let selection_options = cell(positions.selection_options)?;
        let selection_options = if selection_options.trim().is_empty() {
            None
        } else {
            Some(selection_options.to_string())
        };

        let field = CustomField::new(
            cell(positions.name)?,
            cell(positions.label)?,
            field_type_id,
            input_type_id,
            selection_options,
        )
        .with_context(|| format!("row {row_index}: failed to create custom field"))?;

        fields.push(field);
    }

    Ok(fields)
}

/// The cell at `index`, or an error when the row is too short to have one.
fn column(row: &StringRecord, index: usize) -> anyhow::Result<&str> {
    row.get(index).with_context(|| {
        format!(
            "no column {} in a row of {}",
            index.saturating_add(1),
            row.len()
        )
    })
}
