//! The theme sweep's layers. An element with a view transition layer of its own is drawn as two
//! snapshots, the outgoing one under the incoming one, so a drawer's see-through shadow would show
//! twice. The Themes drawer stays in the page's snapshot, and so does everything it covers.

const SHEET: &str = include_str!("../assets/main.css");

#[test]
fn nothing_is_a_layer_of_its_own_while_the_themes_drawer_is_open() {
    let closed = ".theme-wrapper:not(:has(.theme-picker-sheet .bottom-sheet.show)) ";
    let layers: Vec<&str> = SHEET
        .split('}')
        .filter(|rule| rule.contains("view-transition-name:"))
        .filter_map(|rule| rule.split_once('{'))
        .filter_map(|(selector, _)| selector.trim().lines().last())
        .collect();
    let want = [".phone-viewport", ".nav-wrapper"].map(|layer| format!("{closed}{layer}"));
    assert_eq!(layers, want);
}
