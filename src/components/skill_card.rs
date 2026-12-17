use leptos::prelude::*;

use crate::components::{Link, SkillIcon};
use crate::models;

#[component]
pub fn SkillCard(skill: models::Skill) -> impl IntoView {
    let year_text = if skill.years() <= 1.0 {
        "year"
    } else {
        "years"
    };
    let experience_text = format!("{} {} of experience", skill.years(), year_text);

    view! {
        <Link
            href=skill.url()
            class="flex gap-3 items-center p-4 w-full border transition-colors duration-150 focus-ring border-line bg-surface-deep hover:border-ink-muted/50"
            external=true
        >
            <SkillIcon skill=skill class="w-10 h-10 shrink-0" />
            <div class="min-w-0">
                <h3 class="font-semibold text-ink">{skill.title()}</h3>
                <p class="text-ink-muted">{experience_text}</p>
            </div>
        </Link>
    }
}
