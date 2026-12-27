//! Status colors mean an outcome. Decoration draws from the palette slots. Every
//! status reference in the stylesheet must be one of these selectors.

const ALLOWED: [&str; 12] = [
    ".not-found h1",
    ".not-found-page .panel-title",
    ".theme-wrapper .panel-action.btn-danger",
    ".demo-bad::after",
    ".advent-box.advent-good",
    ".advent-box.advent-bad",
    ".advent-bar",
    ".advent-star.advent-lit",
    ".zwipe-fill.zwipe-met",
    ".zwipe-fill.zwipe-over",
    ".zwipe-dot",
    ".zwipe-dot.zwipe-skipped",
];

#[test]
fn status_colors_only_where_they_mean_something() {
    let offenders: Vec<String> = orangui::status_uses(include_str!("../assets/main.css"))
        .into_iter()
        .filter(|u| !ALLOWED.contains(&u.selector.as_str()))
        .map(|u| format!("{} uses {}", u.selector, u.variable))
        .collect();
    assert!(
        offenders.is_empty(),
        "status colors used as decoration (move to a --palette-N slot, or add the selector to ALLOWED if it marks an outcome):\n  {}",
        offenders.join("\n  ")
    );
}
