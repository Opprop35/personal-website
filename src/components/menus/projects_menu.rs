use leptos::prelude::*;

use crate::components::menus::Menu;
use crate::components::NavButton;
use crate::content::projects::ProjectId;

#[component]
pub fn ProjectsMenu() -> impl IntoView {
    let trigger = view! { <NavButton>"Projects"</NavButton> };

    let items = ProjectId::ALL
        .iter()
        .copied()
        .map(|id| {
            let project = id.project();
            view! {
                <a class="menu-button" role="menuitem" href=project.path()>
                    {project.title}
                </a>
            }
        })
        .collect_view();

    view! {
        <Menu trigger=trigger>
            {items}
        </Menu>
    }
}
