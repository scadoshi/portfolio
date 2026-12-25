//! What debug mode can do with a field, and the keys that pick it.

/// The choice for one field in debug mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DebugAction {
    /// Create the field.
    Process,
    /// Go on to the next field.
    Skip,
    /// Stop debug mode.
    Quit,
}

impl DebugAction {
    /// What a typed choice picks; `None` for one the app asks again after.
    pub(crate) fn from_choice(choice: &str) -> Option<Self> {
        match choice {
            "1" => Some(Self::Process),
            "2" => Some(Self::Skip),
            "3" => Some(Self::Quit),
            _ => None,
        }
    }
}
