use leptos::prelude::*;

use crate::components::Paragraphs;
use crate::content::layout::FOOTER;

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="py-3 px-4 print:hidden bg-surface-deep text-ink-muted">
            <Paragraphs paragraphs=&FOOTER class="text-center" />
        </footer>
    }
}
