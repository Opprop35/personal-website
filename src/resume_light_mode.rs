use std::sync::LazyLock;

use leptos::prelude::*;

pub static RESUME_LIGHT_MODE: LazyLock<RwSignal<bool>> = LazyLock::new(|| RwSignal::new(false));
