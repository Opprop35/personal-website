use leptos::prelude::*;
use wasm_bindgen::prelude::*;

use crate::{
    content::identity::{NAME, ROLE},
    locale::resume_label,
};

#[component]
pub fn DownloadButton(light: RwSignal<bool>) -> impl IntoView {
    view! {
        <button
            type="button"
            class="inline-flex gap-2 items-center py-2 px-3 text-[12px] bg-button"
            on:click=move |_| download(light.get())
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

fn download(printer_friendly: bool) {
    let document = document();
    let previous_title = document.title();
    document.set_title(&print_title(printer_friendly));

    let restore = Closure::once_into_js(move || document.set_title(&previous_title))
        .unchecked_into::<js_sys::Function>();

    let _ = window().add_event_listener_with_callback("afterprint", &restore);
    window().print().ok();
}

fn print_title(printer_friendly: bool) -> String {
    let mut parts: Vec<&str> = [NAME, ROLE, resume_label()].to_vec();
    if printer_friendly {
        parts.push("printer friendly");
    }
    parts
        .iter()
        .copied()
        .map(pascal_case)
        .collect::<Vec<_>>()
        .join("-")
}

fn pascal_case(word: &str) -> String {
    word.split(' ')
        .map(|w| {
            let mut chars = w.chars();
            let first = chars.next().unwrap_or(' ');
            format!(
                "{}{}",
                first.to_ascii_uppercase(),
                chars.as_str().to_ascii_lowercase()
            )
        })
        .collect::<Vec<_>>()
        .join("")
}
