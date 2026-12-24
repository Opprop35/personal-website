use leptos::prelude::*;

use crate::components::{Link, SkillIcon};
use crate::models;

#[component]
pub fn SkillItem(skill: models::Skill, light: RwSignal<bool>) -> impl IntoView {
    view! {
        <li>
            <Link
                href=skill.url()
                class="inline-flex items-center hover:underline focus-ring gap-[1.5mm]"
                external=true
            >
                <SkillIcon skill=skill light=light />
                {skill.title()}
            </Link>
        </li>
    }
}
