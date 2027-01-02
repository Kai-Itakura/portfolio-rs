use std::collections::HashMap;
use std::sync::PoisonError;

use crate::domain::project::project_kind::Personal;
use crate::domain::project::publication::Publication;
use crate::domain::project::work_id::WorkId;
use crate::domain::project::{AnyProject, Project};
use crate::domain::technology::Technology;
use crate::domain::technology::technology_id::TechnologyId;
use crate::infrastructure::in_memory_db::InMemoryDb;

pub struct Works {
    pub items: Vec<WorksItem>,
}

pub struct WorksItem {
    /// `/works/{スラッグ}` のパスとパンくずに使う
    pub slug: String,
    pub title: String,
    pub description: String,
    pub technologies: Vec<String>,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "カードが画像を出すようになるまでの間")
    )]
    pub card_image: String,
    #[cfg_attr(not(test), expect(dead_code, reason = "作品詳細から使うまでの間"))]
    pub live_site: Option<String>,
}

/// DB から読んだ作品 1 件分。公開中の個人開発だけで、技術は名前に置き換え済み
struct WorksRow {
    /// 並べるためだけに持つ。表示には出さない
    id: WorkId,
    slug: String,
    title: String,
    description: String,
    technologies: Vec<String>,
    card_image: String,
    live_site: Option<String>,
}

pub fn get_works(db: &InMemoryDb) -> Works {
    let rows = fetch_works_rows(db);
    to_works(rows)
}

/// 公開中の個人開発のうち、作品を持つものを読む。登録されていない技術の ID は飛ばす
fn fetch_works_rows(db: &InMemoryDb) -> Vec<WorksRow> {
    let projects = db.projects.read().unwrap_or_else(PoisonError::into_inner);
    projects
        .values()
        .filter_map(|project| match project {
            AnyProject::Professional(_) => None,
            AnyProject::Personal(project) => to_works_row(project, &db.technologies),
        })
        .collect()
}

/// 作品が持つのは題と説明だけで、技術は案件のものをそのまま見せる
fn to_works_row(
    project: &Project<Personal>,
    technologies: &HashMap<TechnologyId, Technology>,
) -> Option<WorksRow> {
    if project.publication != Publication::Published {
        return None;
    }
    let work = project.kind.work.as_ref()?;
    Some(WorksRow {
        id: work.id,
        slug: work.slug.as_str().to_string(),
        title: work.title.clone(),
        description: work.description.clone(),
        technologies: project
            .tech_stack
            .iter()
            .filter_map(|id| technologies.get(id))
            .map(|technology| technology.name.clone())
            .collect(),
        card_image: work.card_image.as_str().to_string(),
        live_site: work.live_site.clone(),
    })
}

fn to_works(rows: Vec<WorksRow>) -> Works {
    Works {
        items: sort_works_rows(rows)
            .into_iter()
            .map(to_works_item)
            .collect(),
    }
}

/// 作品 ID の昇順。作品を作った順になる
fn sort_works_rows(mut rows: Vec<WorksRow>) -> Vec<WorksRow> {
    rows.sort_by_key(|row| row.id);
    rows
}

fn to_works_item(row: WorksRow) -> WorksItem {
    WorksItem {
        slug: row.slug,
        title: row.title,
        description: row.description,
        technologies: sort_names(row.technologies),
        card_image: row.card_image,
        live_site: row.live_site,
    }
}

fn sort_names(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::RwLock;

    use chrono::Month;
    use ulid::Ulid;

    use super::*;
    use crate::domain::project::image_key::ImageKey;
    use crate::domain::project::period::Period;
    use crate::domain::project::project_id::ProjectId;
    use crate::domain::project::project_kind::{Professional, ProjectKind};
    use crate::domain::project::slug::Slug;
    use crate::domain::project::work::Work;
    use crate::domain::project::year_month::YearMonth;
    use crate::domain::technology::category::Category;

    fn build_technology_id(n: u128) -> TechnologyId {
        TechnologyId::from(Ulid::from(n))
    }

    fn build_technology(n: u128, name: &str) -> Technology {
        Technology {
            id: build_technology_id(n),
            name: name.to_string(),
            category: Category::Language,
        }
    }

    fn build_work(n: u128, live_site: Option<&str>) -> Work {
        Work {
            id: WorkId::from(Ulid::from(n)),
            slug: Slug::from_text(&format!("work-{n}")).unwrap(),
            title: format!("作品{n}"),
            description: format!("作品{n}の説明"),
            live_site: live_site.map(|url| url.to_string()),
            body: format!("作品{n}の本文"),
            card_image: ImageKey::from(format!("card-{n}")),
            mock_up: ImageKey::from(format!("mock-{n}")),
        }
    }

    fn build_project<K: ProjectKind>(
        n: u128,
        publication: Publication,
        technologies: &[u128],
        kind: K,
    ) -> Project<K> {
        let start = YearMonth {
            year: 2026,
            month: Month::May,
        };
        Project::new(
            ProjectId::from(Ulid::from(n)),
            format!("案件{n}"),
            format!("案件{n}の説明"),
            Period::from_dates(start, None).unwrap(),
            technologies
                .iter()
                .map(|n| build_technology_id(*n))
                .collect(),
            publication,
            kind,
        )
    }

    fn build_personal(
        n: u128,
        publication: Publication,
        technologies: &[u128],
        work: Option<Work>,
    ) -> AnyProject {
        AnyProject::Personal(build_project(
            n,
            publication,
            technologies,
            Personal { work },
        ))
    }

    fn build_professional(n: u128, publication: Publication) -> AnyProject {
        AnyProject::Professional(build_project(n, publication, &[], Professional))
    }

    fn build_db(projects: Vec<AnyProject>, technologies: Vec<Technology>) -> InMemoryDb {
        let projects = projects
            .into_iter()
            .map(|project| {
                let id = match &project {
                    AnyProject::Professional(project) => project.id,
                    AnyProject::Personal(project) => project.id,
                };
                (id, project)
            })
            .collect();
        let technologies = technologies
            .into_iter()
            .map(|technology| (technology.id, technology))
            .collect::<HashMap<_, _>>();
        InMemoryDb {
            projects: RwLock::new(projects),
            technologies,
        }
    }

    fn get_item_titles(items: &[WorksItem]) -> Vec<&str> {
        items.iter().map(|item| item.title.as_str()).collect()
    }

    #[test]
    fn get_works_returns_items_in_work_id_order_when_db_has_several_works() {
        let db = build_db(
            vec![
                build_personal(1, Publication::Published, &[], Some(build_work(30, None))),
                build_personal(2, Publication::Published, &[], Some(build_work(10, None))),
                build_personal(3, Publication::Published, &[], Some(build_work(20, None))),
            ],
            vec![],
        );

        let result = get_works(&db);

        assert_eq!(
            get_item_titles(&result.items),
            ["作品10", "作品20", "作品30"]
        );
    }

    #[test]
    fn get_works_returns_work_title_and_description_when_project_has_work() {
        let db = build_db(
            vec![build_personal(
                1,
                Publication::Published,
                &[],
                Some(build_work(10, Some("https://example.com"))),
            )],
            vec![],
        );

        let result = get_works(&db);

        let [item] = result.items.as_slice() else {
            panic!("expected one item");
        };
        assert_eq!(item.title, "作品10");
        assert_eq!(item.description, "作品10の説明");
        assert_eq!(item.card_image, "card-10");
        assert_eq!(item.live_site.as_deref(), Some("https://example.com"));
    }

    #[test]
    fn get_works_returns_work_slug_when_project_has_work() {
        let db = build_db(
            vec![build_personal(
                1,
                Publication::Published,
                &[],
                Some(build_work(10, None)),
            )],
            vec![],
        );

        let result = get_works(&db);

        assert_eq!(result.items[0].slug, "work-10");
    }

    #[test]
    fn get_works_excludes_project_when_unpublished() {
        let db = build_db(
            vec![
                build_personal(1, Publication::Unpublished, &[], Some(build_work(10, None))),
                build_personal(
                    2,
                    Publication::RemovedUpstream,
                    &[],
                    Some(build_work(20, None)),
                ),
            ],
            vec![],
        );

        let result = get_works(&db);

        assert!(result.items.is_empty());
    }

    #[test]
    fn get_works_excludes_project_when_personal_project_has_no_work() {
        let db = build_db(
            vec![build_personal(1, Publication::Published, &[], None)],
            vec![],
        );

        let result = get_works(&db);

        assert!(result.items.is_empty());
    }

    #[test]
    fn get_works_excludes_project_when_professional() {
        let db = build_db(vec![build_professional(1, Publication::Published)], vec![]);

        let result = get_works(&db);

        assert!(result.items.is_empty());
    }

    #[test]
    fn get_works_returns_project_technologies_sorted_when_project_has_several() {
        let db = build_db(
            vec![build_personal(
                1,
                Publication::Published,
                &[10, 11, 12],
                Some(build_work(10, None)),
            )],
            vec![
                build_technology(10, "Topcoat"),
                build_technology(11, "Docker"),
                build_technology(12, "Rust"),
            ],
        );

        let result = get_works(&db);

        assert_eq!(result.items[0].technologies, ["Docker", "Rust", "Topcoat"]);
    }

    #[test]
    fn get_works_skips_technology_when_not_registered() {
        let db = build_db(
            vec![build_personal(
                1,
                Publication::Published,
                &[10, 99],
                Some(build_work(10, None)),
            )],
            vec![build_technology(10, "Rust")],
        );

        let result = get_works(&db);

        assert_eq!(result.items[0].technologies, ["Rust"]);
    }
}
