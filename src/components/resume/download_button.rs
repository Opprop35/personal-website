use leptos::prelude::*;

#[component]
pub fn DownloadButton() -> impl IntoView {
    view! {
        <button
            type="button"
            class="inline-flex gap-2 items-center py-2 px-3 text-[12px] bg-button"
            on:click=move |_| {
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
    }
}
