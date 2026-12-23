//! The theme sweep's layers. An element with a view transition layer of its own is drawn as two
//! snapshots, the outgoing one under the incoming one, so a drawer's see-through shadow would show
//! twice. The Themes drawer stays in the page's snapshot, and so does everything it covers.

const SHEET: &str = include_str!("../assets/main.css");

#[test]
fn nothing_on_the_page_is_a_layer_of_its_own() {
    let layers: Vec<&str> = SHEET
        .split('}')
        .filter(|rule| rule.contains("view-transition-name:"))
        .filter_map(|rule| rule.split_once('{'))
        .filter_map(|(selector, _)| selector.trim().lines().last())
        .collect();
    assert!(layers.is_empty(), "{layers:?}");
}
