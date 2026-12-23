//! The nav's Projects menu: the kit's dropdown holding every project's link
//! under its section's name, the current project marked.
//!
//! The links are always in the page, open or shut, so the prerendered HTML
//! carries every one of them.

use dioxus::document;
use dioxus::prelude::*;
use orangui::NavDropdown;

use crate::Route;
use crate::data::Section;

/// Moves the focus `__STEP__` rows from the focused one, wrapping at the ends.
/// With no row focused, down takes the first and up the last. It waits two
/// frames, so a menu that has just opened has its rows showing.
const FOCUS_ROW_JS: &str = "requestAnimationFrame(() => requestAnimationFrame(() => { const rows = [...document.querySelectorAll('.projects-menu a.nav-dropdown-item')]; if (!rows.length) return; const at = rows.indexOf(document.activeElement); const step = __STEP__; const next = at < 0 ? (step > 0 ? 0 : rows.length - 1) : (at + step + rows.length) % rows.length; rows[next].focus(); }));";

/// The project whose pages `route` is one of.
fn current_slug(route: &Route) -> Option<&str> {
    match route {
        Route::ProjectDetail { slug } => Some(slug),
        Route::CairnPrivacy {} | Route::CairnChangelog {} => Some("cairn"),
        Route::Home {}
        | Route::OldProjects {}
        | Route::Contribute {}
        | Route::OldSideQuests {}
        | Route::OldSideQuest { .. }
        | Route::NotFound { .. } => None,
    }
}

/// The "Projects" trigger and its menu. `open` is the nav's, so Escape can shut
/// the menu from anywhere, and `on_pick` runs when a project is chosen.
#[component]
pub(crate) fn ProjectsMenu(open: Signal<bool>, on_pick: EventHandler) -> Element {
    let mut open = open;
    let route = use_route::<Route>();
    let current = current_slug(&route);
    rsx! {
        div {
            class: if current.is_some() { "projects-menu current" } else { "projects-menu" },
            onkeydown: move |event| {
                let step = match event.key() {
                    Key::ArrowDown => "1",
                    Key::ArrowUp => "-1",
                    _ => return,
                };
                event.prevent_default();
                open.set(true);
                document::eval(&FOCUS_ROW_JS.replace("__STEP__", step));
            },
            NavDropdown { open, label: "Projects".to_string(),
                for section in Section::ALL {
                    div { key: "{section.name()}", class: "projects-group",
                        div { class: "nav-dropdown-label", "{section.name()}" }
                        for project in section.projects() {
                            Link {
                                key: "{project.slug}",
                                to: Route::ProjectDetail { slug: project.slug.to_string() },
                                class: if current == Some(project.slug) { "nav-dropdown-item active" } else { "nav-dropdown-item" },
                                onclick: move |_| {
                                    open.set(false);
                                    on_pick.call(());
                                },
                                "{project.name}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_projects_own_pages_mark_it_and_the_rest_mark_none() {
        let detail = Route::ProjectDetail {
            slug: "heron".to_string(),
        };
        assert_eq!(current_slug(&detail), Some("heron"));
        assert_eq!(current_slug(&Route::CairnPrivacy {}), Some("cairn"));
        assert_eq!(current_slug(&Route::CairnChangelog {}), Some("cairn"));
        assert_eq!(current_slug(&Route::Home {}), None);
        assert_eq!(current_slug(&Route::Contribute {}), None);
    }
}
