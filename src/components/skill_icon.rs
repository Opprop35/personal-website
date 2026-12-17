use leptos::prelude::*;

use crate::{assets::image, models};

#[component]
pub fn SkillIcon(
    skill: models::Skill,
    #[prop(default = "w-[1.4em]")] class: &'static str,
    #[prop(optional)] light: Option<RwSignal<bool>>,
) -> impl IntoView {
    let src = move || {
        let light = light.as_ref().is_some_and(|light| light.get());
        image(skill.image(light))
    };
    view! {
        <span class=format!("inline-flex {class}")>
            <img class="h-full w-full object-contain" src=src alt=skill.alt() />
        </span>
    }
}
