use crate::models::organization::Organization;
use crate::models::paragraph::Paragraph;
use crate::models::skill::Skill;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExperienceSource {
    Organization(Organization),
    Personal,
}

impl ExperienceSource {
    pub fn name(self) -> &'static str {
        match self {
            Self::Organization(organization) => organization.title(),
            Self::Personal => "Personal Projects",
        }
    }

    pub fn url(self) -> Option<&'static str> {
        match self {
            Self::Organization(organization) => Some(organization.url()),
            Self::Personal => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExperienceData {
    pub source: ExperienceSource,
    pub subtitle: &'static str,
    pub period: &'static str,
    pub details: Option<&'static [Paragraph]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillSection {
    pub title: &'static str,
    pub skills: &'static [Skill],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextSection {
    pub title: &'static str,
    pub items: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsideSection {
    Skills(SkillSection),
    Text(TextSection),
}

impl AsideSection {
    pub const fn skills(title: &'static str, skills: &'static [Skill]) -> Self {
        Self::Skills(SkillSection { title, skills })
    }

    pub const fn text(title: &'static str, items: &'static [&'static str]) -> Self {
        Self::Text(TextSection { title, items })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resume {
    pub sections: &'static [AsideSection],
    pub experience: &'static [ExperienceData],
    pub education: &'static [ExperienceData],
}
