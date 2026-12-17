use crate::content::projects::ProjectId;
use crate::models;

pub const PROJECTS: [ProjectId; 4] = [
    ProjectId::LegoFramework,
    ProjectId::DuckSideOfTheMoon,
    ProjectId::AtticPanic,
    ProjectId::Radorian,
];

pub const OLDER_PROJECTS: [ProjectId; 4] = [
    ProjectId::DucksideOfTheMoonStudent,
    ProjectId::LevelEditorPlugin,
    ProjectId::TwinStickDuckbox,
    ProjectId::FolivorasFall,
];

pub const INTRODUCTION: [models::Paragraph; 3] = [
    models::Paragraph::text(&[models::TextFragment::text(
        "My name is Jesse, I'm a software engineer who has been programming for \
         roughly nine years.",
    )]),
    models::Paragraph::text(&[models::TextFragment::text(
        "I spent most of my career on games, game tooling, and learning game engine \
         architecture. Having said that, recently I'm interested in exploring other areas of \
         software engineering such as research software engineering and cyber security.",
    )]),
    models::Paragraph::text(&[
        models::TextFragment::text("My favourite tools at the moment are "),
        models::TextFragment::skill(models::Skill::Rust),
        models::TextFragment::text(", "),
        models::TextFragment::skill(models::Skill::Bevy),
        models::TextFragment::text(", "),
        models::TextFragment::skill(models::Skill::ArchLinux),
        models::TextFragment::text(", and "),
        models::TextFragment::skill(models::Skill::LazyVim),
        models::TextFragment::text(
            ", but I'm experienced in various other Languages, Game Engines and IDEs as well.",
        ),
    ]),
];
