pub(crate) mod benchmark;
pub(crate) mod changelog;
pub(crate) mod chart;
pub(crate) mod code_block;
pub(crate) mod cta;
pub(crate) mod fleet;
pub(crate) mod footer;
pub(crate) mod hand;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "only its tests use it until they may be deleted")
)]
pub(crate) mod heatmap;
pub(crate) mod linked_text;
pub(crate) mod name_art;
pub(crate) mod navbar;
pub(crate) mod orangui_phone;
pub(crate) mod orangui_showcase;
pub(crate) mod page_meta;
pub(crate) mod project_row;
#[expect(dead_code, reason = "only its tests use it until they may be deleted")]
pub(crate) mod splash;
