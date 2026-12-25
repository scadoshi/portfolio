//! An action, with the two of its fields the import decides by.

/// The action's unique ID, the number Halo keeps in the action ID custom field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ActionId(u64);

impl ActionId {
    /// The ID `id`.
    pub(crate) const fn new(id: u64) -> Self {
        Self(id)
    }
}

impl std::fmt::Display for ActionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// An action as a row of an input file holds it.
#[derive(Debug, Clone)]
pub(crate) struct ActionObject {
    /// The ticket the action belongs to.
    pub ticket_id: u32,
    /// The action's unique ID, sent under the configured custom field.
    pub action_id: ActionId,
}

impl ActionObject {
    /// The action's unique ID.
    pub(crate) fn action_id(&self) -> ActionId {
        self.action_id
    }
}
