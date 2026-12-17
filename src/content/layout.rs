use crate::models;

pub const FOOTER: [models::Paragraph; 1] = [models::Paragraph::text(&[
    models::TextFragment::text("Website made using "),
    models::TextFragment::skill(models::Skill::Leptos),
    models::TextFragment::text(" & "),
    models::TextFragment::skill(models::Skill::Tailwind),
])];
