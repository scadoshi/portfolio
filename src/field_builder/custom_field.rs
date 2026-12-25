//! A custom field built from one CSV row.

pub(crate) mod field_type;
pub(crate) mod label;
pub(crate) mod name;

use thiserror::Error;

use crate::field_builder::custom_field::field_type::{FieldType, ParseFieldTypeError};
use crate::field_builder::custom_field::label::{Label, ParseLabelError};
use crate::field_builder::custom_field::name::{Name, ParseNameError};

/// Why a row is not a valid custom field. Each message starts with the column at fault.
#[derive(Error, Debug)]
pub(crate) enum InvalidCustomField {
    /// The `name` column is invalid.
    #[error("name {0}")]
    Name(#[from] ParseNameError),
    /// The `label` column is invalid.
    #[error("label {0}")]
    Label(#[from] ParseLabelError),
    /// The type columns or the options are invalid.
    #[error(transparent)]
    FieldType(#[from] ParseFieldTypeError),
}

/// One field to create, validated.
#[derive(Debug, Clone)]
pub(crate) struct CustomField {
    /// The internal name.
    pub(crate) name: Name,
    /// What users see.
    pub(crate) label: Label,
    /// The type, input type and options.
    pub(crate) field_type: FieldType,
}
impl CustomField {
    /// A field from a row's cells. `selection_options` is split on commas.
    ///
    /// # Errors
    ///
    /// Fails when the name, label, type ids or options are invalid, as
    /// [`InvalidCustomField`] names.
    pub(crate) fn new(
        name: &str,
        label: &str,
        field_type_id: u8,
        input_type_id: Option<u8>,
        selection_options: Option<String>,
    ) -> Result<Self, InvalidCustomField> {
        let name = Name::new(name)?;
        let label = Label::new(label)?;
        let selection_options = match selection_options {
            Some(options) => options.split(',').map(String::from).collect(),
            None => vec![],
        };
        let field_type = FieldType::new(field_type_id, input_type_id, selection_options)?;

        Ok(Self {
            name,
            label,
            field_type,
        })
    }
}
