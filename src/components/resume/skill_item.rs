use leptos::prelude::*;

use crate::components::{Link, SkillIcon};
use crate::{models, resume_light_mode::RESUME_LIGHT_MODE};

#[component]
pub fn SkillItem(skill: models::Skill) -> impl IntoView {
    let light = *RESUME_LIGHT_MODE;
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
