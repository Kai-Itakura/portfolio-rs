//! v1 のデータ（`data/v1.jsonc`）を読み、ドメインの型に変換する。
//!
//! ファイルはコンパイル時に `include_str!` で埋め込み、起動時に 1 度だけ読む。
//! ドメインの型は JSONC を知らないので、ここで受け取り用の型に読んでから、
//! ドメインの生成関数（`Period::from_dates` など）を通して変換する。

use std::collections::HashSet;
use std::fmt;

use chrono::Month;
use serde::Deserialize;
use ulid::Ulid;

use crate::domain::project::image_key::ImageKey;
use crate::domain::project::period::{Period, PeriodError};
use crate::domain::project::project_id::ProjectId;
use crate::domain::project::project_kind::{Personal, Professional};
use crate::domain::project::publication::Publication;
use crate::domain::project::slug::{Slug, SlugError};
use crate::domain::project::work::Work;
use crate::domain::project::work_id::WorkId;
use crate::domain::project::year_month::YearMonth;
use crate::domain::project::{AnyProject, Project};
use crate::domain::technology::Technology;
use crate::domain::technology::category::Category;
use crate::domain::technology::technology_id::TechnologyId;

const V1_DATA: &str = include_str!("../../data/v1.jsonc");

/// 作品の本文（Markdown）。`include_str!` はリテラルのパスしか受け付けないので、
/// 作品 ID と `content/<作品 ID>.md` の対応をここに 1 行ずつ書く。
const WORK_BODIES: &[(&str, &str)] = &[
    (
        "01MA2E40AH1PE2Z3G3E0HRVAQ1",
        include_str!("../../content/01MA2E40AH1PE2Z3G3E0HRVAQ1.md"),
    ),
    (
        "01MA2E40AH1PE2Z3G3E0HRVJEG",
        include_str!("../../content/01MA2E40AH1PE2Z3G3E0HRVJEG.md"),
    ),
];

/// 変換を終えた v1 のデータ。
pub struct V1Data {
    pub technologies: Vec<Technology>,
    pub projects: Vec<AnyProject>,
}

#[derive(Debug)]
pub enum LoadError {
    Parse(String),
    InvalidId(String),
    InvalidYearMonth(String),
    InvalidPeriod { project: String, error: PeriodError },
    UnknownTechnology { project: String, technology: String },
    WorkOnProfessionalProject(String),
    MissingWorkBody(String),
    InvalidSlug { work: String, error: SlugError },
    DuplicateSlug(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "cannot parse the file: {message}"),
            Self::InvalidId(id) => write!(f, "invalid ULID: {id}"),
            Self::InvalidYearMonth(text) => {
                write!(f, "invalid year and month (expected YYYY-MM): {text}")
            }
            Self::InvalidPeriod { project, error } => {
                write!(f, "invalid period in project {project}: {error:?}")
            }
            Self::UnknownTechnology {
                project,
                technology,
            } => write!(f, "project {project} uses unknown technology {technology}"),
            Self::WorkOnProfessionalProject(project) => {
                write!(f, "professional project {project} must not have a work")
            }
            Self::MissingWorkBody(work) => {
                write!(
                    f,
                    "work {work} has no body in WORK_BODIES (content/{work}.md)"
                )
            }
            Self::InvalidSlug { work, error } => {
                write!(f, "invalid slug in work {work}: {error:?}")
            }
            Self::DuplicateSlug(slug) => {
                write!(f, "slug {slug} is used by more than one work")
            }
        }
    }
}

impl std::error::Error for LoadError {}

pub fn load_v1_data() -> Result<V1Data, LoadError> {
    parse_v1_data(V1_DATA)
}

fn parse_v1_data(text: &str) -> Result<V1Data, LoadError> {
    let file: FileData = jsonc_parser::parse_to_serde_value(text, &Default::default())
        .map_err(|error| LoadError::Parse(error.to_string()))?;

    let technologies = file
        .technologies
        .into_iter()
        .map(convert_technology)
        .collect::<Result<Vec<_>, _>>()?;
    let known: HashSet<TechnologyId> = technologies
        .iter()
        .map(|technology| technology.id)
        .collect();
    let projects = file
        .projects
        .into_iter()
        .map(|data| convert_project(data, &known))
        .collect::<Result<Vec<_>, _>>()?;
    ensure_unique_slugs(&projects)?;

    Ok(V1Data {
        technologies,
        projects,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileData {
    technologies: Vec<TechnologyData>,
    projects: Vec<ProjectData>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TechnologyData {
    id: String,
    name: String,
    category: CategoryData,
}

#[derive(Deserialize)]
enum CategoryData {
    Language,
    Framework,
    Database,
    Infrastructure,
    BusinessTool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProjectData {
    id: String,
    kind: KindData,
    title: String,
    description: String,
    period: PeriodData,
    tech_stack: Vec<String>,
    publication: PublicationData,
    work: Option<WorkData>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum KindData {
    Professional,
    Personal,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PeriodData {
    start: String,
    end: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum PublicationData {
    Published,
    Unpublished,
    RemovedUpstream,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WorkData {
    id: String,
    slug: String,
    title: String,
    description: String,
    live_site: Option<String>,
    card_image: String,
    mock_up: String,
}

fn convert_technology(data: TechnologyData) -> Result<Technology, LoadError> {
    Ok(Technology {
        id: TechnologyId::from(parse_ulid(&data.id)?),
        name: data.name,
        category: match data.category {
            CategoryData::Language => Category::Language,
            CategoryData::Framework => Category::Framework,
            CategoryData::Database => Category::Database,
            CategoryData::Infrastructure => Category::Infrastructure,
            CategoryData::BusinessTool => Category::BusinessTool,
        },
    })
}

fn convert_project(
    data: ProjectData,
    known: &HashSet<TechnologyId>,
) -> Result<AnyProject, LoadError> {
    let id = ProjectId::from(parse_ulid(&data.id)?);
    let period = Period::from_dates(
        parse_year_month(&data.period.start)?,
        data.period
            .end
            .as_deref()
            .map(parse_year_month)
            .transpose()?,
    )
    .map_err(|error| LoadError::InvalidPeriod {
        project: data.id.clone(),
        error,
    })?;
    let tech_stack = data
        .tech_stack
        .iter()
        .map(|technology| {
            let technology_id = TechnologyId::from(parse_ulid(technology)?);
            if known.contains(&technology_id) {
                Ok(technology_id)
            } else {
                Err(LoadError::UnknownTechnology {
                    project: data.id.clone(),
                    technology: technology.clone(),
                })
            }
        })
        .collect::<Result<HashSet<_>, _>>()?;
    let publication = match data.publication {
        PublicationData::Published => Publication::Published,
        PublicationData::Unpublished => Publication::Unpublished,
        PublicationData::RemovedUpstream => Publication::RemovedUpstream,
    };

    Ok(match data.kind {
        KindData::Professional => {
            if data.work.is_some() {
                return Err(LoadError::WorkOnProfessionalProject(data.id));
            }
            AnyProject::Professional(Project::new(
                id,
                data.title,
                data.description,
                period,
                tech_stack,
                publication,
                Professional,
            ))
        }
        KindData::Personal => {
            let work = data.work.map(convert_work).transpose()?;
            AnyProject::Personal(Project::new(
                id,
                data.title,
                data.description,
                period,
                tech_stack,
                publication,
                Personal { work },
            ))
        }
    })
}

/// スラッグは URL になるので、作品をまたいで重なっていないことを確かめる。
fn ensure_unique_slugs(projects: &[AnyProject]) -> Result<(), LoadError> {
    let mut seen: HashSet<&Slug> = HashSet::new();
    for project in projects {
        let AnyProject::Personal(project) = project else {
            continue;
        };
        let Some(work) = project.kind.work.as_ref() else {
            continue;
        };
        if !seen.insert(&work.slug) {
            return Err(LoadError::DuplicateSlug(work.slug.as_str().to_string()));
        }
    }
    Ok(())
}

fn convert_work(data: WorkData) -> Result<Work, LoadError> {
    let body = WORK_BODIES
        .iter()
        .find(|(id, _)| *id == data.id)
        .map(|(_, body)| *body)
        .ok_or_else(|| LoadError::MissingWorkBody(data.id.clone()))?;
    let slug = Slug::from_text(&data.slug).map_err(|error| LoadError::InvalidSlug {
        work: data.id.clone(),
        error,
    })?;
    Ok(Work {
        id: WorkId::from(parse_ulid(&data.id)?),
        slug,
        title: data.title,
        description: data.description,
        live_site: data.live_site,
        body: body.to_string(),
        card_image: ImageKey::from(data.card_image),
        mock_up: ImageKey::from(data.mock_up),
    })
}

fn parse_ulid(text: &str) -> Result<Ulid, LoadError> {
    Ulid::from_string(text).map_err(|_| LoadError::InvalidId(text.to_string()))
}

fn parse_year_month(text: &str) -> Result<YearMonth, LoadError> {
    let invalid = || LoadError::InvalidYearMonth(text.to_string());
    let (year, month) = text.split_once('-').ok_or_else(invalid)?;
    if year.len() != 4 || month.len() != 2 {
        return Err(invalid());
    }
    let year = year.parse().map_err(|_| invalid())?;
    let month = month.parse::<u8>().map_err(|_| invalid())?;
    let month = Month::try_from(month).map_err(|_| invalid())?;
    Ok(YearMonth { year, month })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `WORK_BODIES` に本文がある作品 ID。本文の無い ID だと、スラッグに辿り着く前に落ちる
    const PORTFOLIO_WORK_ID: &str = "01MA2E40AH1PE2Z3G3E0HRVJEG";
    const STACX_WORK_ID: &str = "01MA2E40AH1PE2Z3G3E0HRVAQ1";
    const PROJECT_IDS: &[&str] = &["01MA2E40AH1PE2Z3G3E0HRTV83", "01MA2E40AH1PE2Z3G3E0HRV2ZJ"];

    /// 作品を持つ公開中の個人開発だけを並べた、最小の v1 のデータ
    fn build_text(works: &[(&str, &str)]) -> String {
        let projects = works
            .iter()
            .zip(PROJECT_IDS)
            .map(|((work_id, slug), project_id)| {
                format!(
                    r#"{{
                        "id": "{project_id}",
                        "kind": "personal",
                        "title": "案件",
                        "description": "案件の説明",
                        "period": {{ "start": "2026-01" }},
                        "techStack": [],
                        "publication": "published",
                        "work": {{
                            "id": "{work_id}",
                            "slug": "{slug}",
                            "title": "作品",
                            "description": "作品の説明",
                            "liveSite": null,
                            "cardImage": "card",
                            "mockUp": "mock"
                        }}
                    }}"#
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(r#"{{ "technologies": [], "projects": [{projects}] }}"#)
    }

    fn get_slugs(data: &V1Data) -> Vec<&str> {
        data.projects
            .iter()
            .filter_map(|project| match project {
                AnyProject::Professional(_) => None,
                AnyProject::Personal(project) => project.kind.work.as_ref(),
            })
            .map(|work| work.slug.as_str())
            .collect()
    }

    #[test]
    fn parse_v1_data_returns_slugs_when_works_have_different_slugs() {
        let text = build_text(&[(PORTFOLIO_WORK_ID, "portfolio"), (STACX_WORK_ID, "stacx")]);

        let result = parse_v1_data(&text);

        let Ok(data) = result else {
            panic!("expected Ok, got an error");
        };
        assert_eq!(get_slugs(&data), ["portfolio", "stacx"]);
    }

    #[test]
    fn parse_v1_data_fails_when_two_works_share_a_slug() {
        let text = build_text(&[(PORTFOLIO_WORK_ID, "stacx"), (STACX_WORK_ID, "stacx")]);

        let result = parse_v1_data(&text);

        assert!(matches!(result, Err(LoadError::DuplicateSlug(slug)) if slug == "stacx"));
    }

    #[test]
    fn parse_v1_data_fails_when_a_slug_is_malformed() {
        let text = build_text(&[(PORTFOLIO_WORK_ID, "My Portfolio")]);

        let result = parse_v1_data(&text);

        assert!(matches!(
            result,
            Err(LoadError::InvalidSlug {
                error: SlugError::InvalidCharacter,
                ..
            })
        ));
    }
}
