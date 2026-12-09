//! One project as a row: its name on a line, what it is under it, the whole
//! row a link to the project's page.

use dioxus::prelude::*;

use crate::Route;

/// Which heading level the name takes, so a row sits under the right parent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Level {
    /// Under the page's h1, as on Home.
    H2,
    /// Under a section's h2, as on Projects.
    H3,
}

/// A project's `name` and one-line `summary` as a link to its page at `slug`.
#[component]
pub(crate) fn ProjectRow(
    slug: &'static str,
    name: &'static str,
    summary: &'static str,
    level: Level,
) -> Element {
    rsx! {
        Link {
            to: Route::ProjectDetail { slug: slug.to_string() },
            class: "project-row",
            match level {
                Level::H2 => rsx! { h2 { "{name}" } },
                Level::H3 => rsx! { h3 { "{name}" } },
            }
            p { "{summary}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Route, data};

    #[test]
    fn every_row_links_to_its_own_page_and_says_what_the_project_is() {
        for project in data::all_projects() {
            let to = Route::ProjectDetail {
                slug: project.slug.to_string(),
            }
            .to_string();
            assert_eq!(to, format!("/projects/{}/", project.slug));
            assert!(
                !project.name.is_empty() && !project.summary.is_empty(),
                "{}",
                project.slug
            );
            assert!(
                data::find_project(project.slug).is_some(),
                "{} has a row but no page",
                project.slug
            );
        }
    }
}
