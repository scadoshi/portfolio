//! One of the nav's section menus: the kit's dropdown under the section's name,
//! holding a link to each of its projects, the current one marked, after its
//! repository with no page here if it has one.
//!
//! The links are always in the page, open or shut, so the prerendered HTML
//! carries every one of them.

use dioxus::document;
use dioxus::prelude::*;
use orangui::NavDropdown;
use orangui::icons::ExternalArrow;

use crate::Route;
use crate::data::{Project, Section};

/// Moves the focus `__STEP__` rows from the focused one in `__SECTION__`'s menu,
/// wrapping at the ends. With no row focused, down takes the first and up the
/// last. It waits two frames, so a menu that has just opened has its rows showing.
const FOCUS_ROW_JS: &str = "requestAnimationFrame(() => requestAnimationFrame(() => { const rows = [...document.querySelectorAll('.section-menu[data-section=\"__SECTION__\"] a.nav-dropdown-item')]; if (!rows.length) return; const at = rows.indexOf(document.activeElement); const step = __STEP__; const next = at < 0 ? (step > 0 ? 0 : rows.length - 1) : (at + step + rows.length) % rows.length; rows[next].focus(); }));";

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

/// The project in `section` whose pages `route` is one of.
fn current_in(section: Section, route: &Route) -> Option<&'static Project> {
    let slug = current_slug(route)?;
    section.projects().iter().find(|p| p.slug == slug)
}

/// `section`'s trigger and menu. `shown` is the nav's one open menu: a menu
/// that opens takes it, which shuts the others, and the nav clears it to shut
/// them all. `on_pick` runs when a project is chosen.
#[component]
pub(crate) fn SectionMenu(
    section: Section,
    shown: Signal<Option<Section>>,
    on_pick: EventHandler,
) -> Element {
    let mut shown = shown;
    // The kit's dropdown sets this one itself, from its trigger and backdrop.
    let mut open = use_signal(|| false);
    use_effect(move || {
        if open() {
            shown.set(Some(section));
        } else if *shown.peek() == Some(section) {
            shown.set(None);
        }
    });
    use_effect(move || {
        if shown() != Some(section) && *open.peek() {
            open.set(false);
        }
    });

    let route = use_route::<Route>();
    let current = current_in(section, &route).map(|p| p.slug);
    rsx! {
        div {
            class: if current.is_some() { "section-menu current" } else { "section-menu" },
            "data-section": section.name(),
            onkeydown: move |event| {
                let step = match event.key() {
                    Key::ArrowDown => "1",
                    Key::ArrowUp => "-1",
                    _ => return,
                };
                event.prevent_default();
                open.set(true);
                document::eval(
                    &FOCUS_ROW_JS.replace("__STEP__", step).replace("__SECTION__", section.name()),
                );
            },
            NavDropdown { open, label: section.name().to_string(),
                if let Some(repo) = section.repo() {
                    a {
                        class: "nav-dropdown-item",
                        href: repo.url,
                        onclick: move |_| {
                            open.set(false);
                            on_pick.call(());
                        },
                        "{repo.label}"
                        ExternalArrow {}
                    }
                }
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

/// `section` in the phone's drawer: its name over a row for each of its projects.
/// `on_pick` runs when one is chosen.
#[component]
pub(crate) fn SectionRows(section: Section, on_pick: EventHandler) -> Element {
    let route = use_route::<Route>();
    let current = current_in(section, &route).map(|p| p.slug);
    rsx! {
        li { class: "nav-drawer-only nav-drawer-section", "{section.name()}" }
        if let Some(repo) = section.repo() {
            li { class: "nav-drawer-only",
                a { href: repo.url, onclick: move |_| on_pick.call(()),
                    "{repo.label}"
                    ExternalArrow {}
                }
            }
        }
        for project in section.projects() {
            li { key: "{project.slug}", class: "nav-drawer-only",
                Link {
                    to: Route::ProjectDetail { slug: project.slug.to_string() },
                    "aria-current": if current == Some(project.slug) { "page" },
                    onclick: move |_| on_pick.call(()),
                    "{project.name}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(route: &Route) -> Vec<(Section, &'static str)> {
        Section::ALL
            .into_iter()
            .filter_map(|section| current_in(section, route).map(|p| (section, p.slug)))
            .collect()
    }

    #[test]
    fn a_projects_own_pages_mark_it_in_its_section_alone() {
        let detail = Route::ProjectDetail {
            slug: "heron".to_string(),
        };
        assert_eq!(marked(&detail), [(Section::Systems, "heron")]);
        let cairn = [(Section::Products, "cairn")];
        assert_eq!(marked(&Route::CairnPrivacy {}), cairn);
        assert_eq!(marked(&Route::CairnChangelog {}), cairn);
        assert_eq!(marked(&Route::Home {}), []);
        assert_eq!(marked(&Route::Contribute {}), []);
    }
}
