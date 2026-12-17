use leptos::prelude::*;

use crate::resume_light_mode::RESUME_LIGHT_MODE;

#[component]
pub fn LightToggle() -> impl IntoView {
    let light = *RESUME_LIGHT_MODE;

    view! {
        <button
            type="button"
            aria-label=move || {
                if light.get() {
                    "Switch to dark theme"
                } else {
                    "Switch to light theme"
                }
            }
            class="inline-flex gap-2 items-center py-2 px-3 text-[12px] bg-button"
            on:click=move |_| light.set(!light.get())
        >
            {move || {
                if light.get() {
                    view! {
                        <svg
                            viewBox="0 0 24 24"
                            fill="currentColor"
                            class="h-[1.1rem] w-[1.1rem]"
                            role="img"
                            aria-hidden="true"
                        >
                            <path d="M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z" />
                        </svg>
                    }
                    .into_any()
                } else {
                    view! {
                        <svg
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            class="h-[1.1rem] w-[1.1rem]"
                            role="img"
                            aria-hidden="true"
                        >
                            <circle cx="12" cy="12" r="4" fill="currentColor" stroke="none" />
                            <path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2m16 0h2M4.93 19.07l1.41-1.41M17.66 7.66l1.41-1.41" />
                        </svg>
                    }
                    .into_any()
                }
            }}
        </button>
    }
}
