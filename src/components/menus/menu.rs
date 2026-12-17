use leptos::prelude::*;

#[component]
pub fn Menu(trigger: impl IntoView, children: Children) -> impl IntoView {
    let open = RwSignal::new(false);
    let wrapper = NodeRef::new();

    view! {
        <div
            class="relative"
            node_ref=wrapper
            on:mouseenter=move |_| open.set(true)
            on:mouseleave=move |_| open.set(false)
            on:focusin=move |_| open.set(true)
            on:focusout=move |_| open.set(false)
        >
            {trigger}
            <div
                class=move || {
                    let state = if open.get() {
                        "visible opacity-100"
                    } else {
                        "invisible opacity-0"
                    };
                    format!(
                        "absolute left-0 top-full z-50 w-max transition-[opacity,visibility] duration-200 rounded-default border border-line bg-surface-deep p-1 shadow-lg {state}"
                    )
                }
                role="menu"
            >
                {children()}
            </div>
        </div>
    }
}
