use leptos::prelude::*;

use crate::{
    assets::image,
    components::{AsideSection, Experience, Link, SkillItem},
    content::{
        identity::{BIRTH_DATE, EMAIL, LOCATION, NAME, PHOTO, ROLE, WEBSITE},
        resume::RESUME,
    },
    locale::resume_label,
    models,
};

fn skill_items(skills: &[models::Skill]) -> impl IntoView {
    skills
        .iter()
        .copied()
        .map(|skill| view! { <SkillItem skill=skill /> })
        .collect_view()
}

fn text_items(items: &[&str]) -> impl IntoView {
    items
        .iter()
        .copied()
        .map(|item| view! { <li>{item}</li> })
        .collect_view()
}

#[component]
pub fn Page() -> impl IntoView {
    document().set_title(&format!("{}_{}-{}", NAME, ROLE, resume_label()));

    let projects = RESUME
        .experience
        .iter()
        .copied()
        .map(|experience| {
            view! { <Experience experience=experience /> }
        })
        .collect_view();

    let education = RESUME
        .education
        .iter()
        .copied()
        .map(|experience| {
            view! { <Experience experience=experience /> }
        })
        .collect_view();

    let personal_details = view! {
        <li>
            <Link href=WEBSITE class="text-link" external=true>
                {WEBSITE}
            </Link>
        </li>
        <li>
            <a href=format!("mailto:{}", EMAIL) class="break-all text-link">
                {EMAIL}
            </a>
        </li>
        <li>{format!("Birth Date: {}", BIRTH_DATE)}</li>
        <li>{LOCATION}</li>
    };

    let sections = RESUME
        .sections
        .iter()
        .copied()
        .map(|section| match section {
            models::AsideSection::Skills(section) => view! { <AsideSection title=section.title inline=true children=skill_items(section.skills) /> }
            .into_any(),
            models::AsideSection::Text(section) => view! { <AsideSection title=section.title children=text_items(section.items) /> }
            .into_any(),
        })
        .collect_view();

    view! {
        <div class="flex overflow-x-auto overscroll-x-contain flex-1 min-h-0 print:overflow-visible">
            <article class="flex flex-col mx-auto ring-1 shrink-0 w-[210mm] ring-line print:min-h-[297mm] print:overflow-hidden print:bg-surface print:ring-0">
                <header class="flex items-center gap-[8mm] bg-surface-deep px-[12mm] py-[9mm]">
                    <img
                        src=image(PHOTO)
                        alt=format!("Portrait of {}", NAME)
                        class="object-cover h-[38mm] w-[38mm] shrink-0 rounded-[2mm]"
                    />
                    <div class="flex-1 min-w-0">
                        <h1 class="font-bold uppercase text-[26px] tracking-[0.06em]">{NAME}</h1>
                        <p class="mt-[1.5mm] text-[14px] text-ink-muted">{ROLE}</p>
                    </div>
                    <button
                        class="inline-flex gap-2 items-center py-2 px-3 print:hidden text-[12px] bg-button"
                        on:click=|_| {
                            window().print().ok();
                        }
                    >
                        <svg
                            viewBox="0 0 24 24"
                            fill="currentColor"
                            class="h-[1.1rem] w-[1.1rem]"
                            role="img"
                            aria-hidden="true"
                        >
                            <path d="M12 16 6 10h4V4h4v6h4l-6 6zm-7 4v-2h14v2H5z" />
                        </svg>
                        "Download PDF"
                    </button>
                </header>

                <div class="flex flex-1">
                    <aside class="w-[68mm] shrink-0 bg-surface-raised px-[7mm] py-[9mm]">
                        <AsideSection title="Personal Details" children=personal_details />
                        {sections}
                    </aside>

                    <div class="flex flex-col flex-1 min-w-0 px-[9mm] py-[8mm]">
                        <section class="break-inside-avoid">
                            <h2 class="font-semibold uppercase text-[16px] tracking-[0.16em] text-ink-muted">
                                "Projects"
                            </h2>
                            <div class="mt-[2.5mm] mb-[6mm] divider" />
                            {projects}
                        </section>
                        <p class="mt-[5mm] text-[13px]">
                            <Link href=WEBSITE class="text-link" external=true>
                                {format!("See {} for more info…", WEBSITE)}
                            </Link>
                        </p>

                        <section class="pt-[6mm] break-inside-avoid">
                            <h2 class="font-semibold uppercase text-[16px] tracking-[0.16em] text-ink-muted">
                                "Education"
                            </h2>
                            <div class="mt-[2.5mm] mb-[6mm] divider" />
                            {education}
                        </section>
                    </div>
                </div>
            </article>
        </div>
    }
}
