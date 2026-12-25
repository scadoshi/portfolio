//! Halo's field types, their input types and selection options.

pub(crate) mod input_types;
use thiserror::Error;

use crate::field_builder::custom_field::field_type::input_types::date_input_type::DateInputType;
use crate::field_builder::custom_field::field_type::input_types::single_select_input_type::SingleSelectInputType;
use crate::field_builder::custom_field::field_type::input_types::text_input_type::TextInputType;

/// Why the type columns or the options are not a valid field type.
#[derive(Debug, Error, PartialEq, Eq)]
pub(crate) enum ParseFieldTypeError {
    /// No field type has this id.
    #[error("field_type_id {0} is not a field type")]
    InvalidFieldTypeId(u8),
    /// The field type has no input type with this id.
    #[error("input_type_id {input_type_id} is not an input type of field_type_id {field_type_id}")]
    InvalidInputType {
        /// The field type asked for.
        field_type_id: u8,
        /// The input type it doesn't have.
        input_type_id: u8,
    },
    /// An option is empty once trimmed.
    #[error("selection_options cannot hold an empty option")]
    EmptyOption,
    /// Options were given for a type that takes none.
    #[error("selection_options are only for field_type_id 2 and 3, not {0}")]
    OptionsWithoutSelection(u8),
    /// A selection type was given no options.
    #[error("selection_options cannot be empty for field_type_id {0}")]
    SelectionWithoutOptions(u8),
}

/// A Halo field type with its input type and options. The selection types
/// always hold at least one option, each trimmed and not empty.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum FieldType {
    /// A single line of text, `field_type_id` 0.
    Text {
        /// What the text may hold.
        input_type: TextInputType,
    },
    /// Multi-line text, `field_type_id` 1.
    Memo,
    /// One choice from a list, `field_type_id` 2.
    SingleSelect {
        /// How the list is shown.
        input_type: SingleSelectInputType,
        /// The choices.
        selection_options: Vec<String>,
    },
    /// Any number of choices from a list, `field_type_id` 3.
    MultiSelect {
        /// The choices.
        selection_options: Vec<String>,
    },
    /// A date, `field_type_id` 4.
    Date {
        /// Date alone or date and time.
        input_type: DateInputType,
    },
    /// A time of day, `field_type_id` 5.
    Time,
    /// A checkbox, `field_type_id` 6.
    Checkbox,
    /// Rich text, `field_type_id` 10.
    Rich,
}
impl FieldType {
    /// The field type for these ids and options. A missing `input_type_id`
    /// means 0; types without input types ignore it.
    ///
    /// # Errors
    ///
    /// Fails when either id is unknown for the type, an option is empty, or
    /// options are missing from a selection type or given to any other.
    pub(crate) fn new(
        field_type_id: u8,
        input_type_id: Option<u8>,
        selection_options: Vec<String>,
    ) -> Result<Self, ParseFieldTypeError> {
        let selection_options: Vec<String> = selection_options
            .into_iter()
            .map(|option| option.trim().to_string())
            .collect();
        if selection_options.iter().any(String::is_empty) {
            return Err(ParseFieldTypeError::EmptyOption);
        }
        let has_options = !selection_options.is_empty();
        let field_type = match field_type_id {
            0 => {
                let input_type_id = input_type_id.unwrap_or(0);
                let input_type = TextInputType::try_from(input_type_id)?;
                Ok(Self::Text { input_type })
            }
            1 => Ok(FieldType::Memo),
            2 => {
                let input_type_id = input_type_id.unwrap_or(0);
                let input_type = SingleSelectInputType::try_from(input_type_id)?;
                Ok(Self::SingleSelect {
                    input_type,
                    selection_options,
                })
            }
            3 => Ok(FieldType::MultiSelect { selection_options }),
            4 => {
                let input_type_id = input_type_id.unwrap_or(0);
                let input_type = DateInputType::try_from(input_type_id)?;
                Ok(Self::Date { input_type })
            }
            5 => Ok(FieldType::Time),
            6 => Ok(FieldType::Checkbox),
            10 => Ok(FieldType::Rich),
            _ => Err(ParseFieldTypeError::InvalidFieldTypeId(field_type_id)),
        }?;
        match (has_options, field_type.selection_options().is_some()) {
            (true, false) => Err(ParseFieldTypeError::OptionsWithoutSelection(field_type_id)),
            (false, true) => Err(ParseFieldTypeError::SelectionWithoutOptions(field_type_id)),
            _ => Ok(field_type),
        }
    }

    /// The input type's id, or `None` for a type without input types.
    pub(crate) fn input_type_id(&self) -> Option<u8> {
        match self {
            FieldType::Text { input_type } => Some(input_type.input_type_id()),
            FieldType::SingleSelect { input_type, .. } => Some(input_type.input_type_id()),
            FieldType::Date { input_type } => Some(input_type.input_type_id()),
            FieldType::Memo
            | FieldType::MultiSelect { .. }
            | FieldType::Time
            | FieldType::Checkbox
            | FieldType::Rich => None,
        }
    }

    /// The options of a selection type, or `None` for any other.
    pub(crate) fn selection_options(&self) -> Option<&[String]> {
        match self {
            FieldType::SingleSelect {
                selection_options, ..
            }
            | FieldType::MultiSelect { selection_options } => Some(selection_options),
            _ => None,
        }
    }

    /// The options joined with `", "`, the form Halo's `new_values` takes.
    /// Halo splits on commas, so a comma inside an option is dropped. Options
    /// read from the CSV never hold one, because the reader splits on commas.
    pub(crate) fn selection_options_string(&self) -> Option<String> {
        self.selection_options().map(|options| {
            options
                .iter()
                .map(|option| option.replace(',', ""))
                .collect::<Vec<String>>()
                .join(", ")
        })
    }

    /// The id Halo uses for this type.
    pub(crate) fn field_type_id(&self) -> u8 {
        match self {
            FieldType::Text { .. } => 0,
            FieldType::Memo => 1,
            FieldType::SingleSelect { .. } => 2,
            FieldType::MultiSelect { .. } => 3,
            FieldType::Date { .. } => 4,
            FieldType::Time => 5,
            FieldType::Checkbox => 6,
            FieldType::Rich => 10,
        }
    }
}
