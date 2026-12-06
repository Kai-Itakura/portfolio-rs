use std::collections::HashMap;
use std::sync::PoisonError;

use crate::domain::project::period::Period;
use crate::domain::project::project_kind::ProjectKind;
use crate::domain::project::publication::Publication;
use crate::domain::project::year_month::YearMonth;
use crate::domain::project::{AnyProject, Project};
use crate::domain::technology::Technology;
use crate::domain::technology::technology_id::TechnologyId;
use crate::infrastructure::in_memory_db::InMemoryDb;

pub struct Timeline {
    pub items: Vec<TimelineItem>,
}

pub struct TimelineItem {
    pub title: String,
    pub description: String,
    pub start: YearMonth,
    pub end: Option<YearMonth>,
    /// 開始月と終了月を両方含めて数えた長さ。継続中は `None`
    pub length_in_months: Option<i32>,
    pub technologies: Vec<String>,
}

pub fn get_timeline(db: &InMemoryDb) -> Timeline {
    let projects = db.projects.read().unwrap_or_else(PoisonError::into_inner);
    let mut items: Vec<TimelineItem> = projects
        .values()
        .filter_map(|project| match project {
            AnyProject::Professional(project) => to_timeline_item(project, &db.technologies),
            AnyProject::Personal(project) => to_timeline_item(project, &db.technologies),
        })
        .collect();
    items.sort_by(|a, b| {
        b.start
            .cmp(&a.start)
            .then_with(|| to_end_sort_key(b.end).cmp(&to_end_sort_key(a.end)))
    });
    Timeline { items }
}

fn to_timeline_item<K: ProjectKind>(
    project: &Project<K>,
    technologies: &HashMap<TechnologyId, Technology>,
) -> Option<TimelineItem> {
    if project.publication != Publication::Published {
        return None;
    }
    let (start, end) = match project.period {
        Period::Past { start, end } => (start, Some(end)),
        Period::Ongoing { start } => (start, None),
    };
    let mut names: Vec<String> = project
        .tech_stack
        .iter()
        .filter_map(|id| technologies.get(id))
        .map(|technology| technology.name.clone())
        .collect();
    names.sort();
    Some(TimelineItem {
        title: project.title.clone(),
        description: project.description.clone(),
        start,
        end,
        length_in_months: end.map(|end| to_length_in_months(start, end)),
        technologies: names,
    })
}

fn to_length_in_months(start: YearMonth, end: YearMonth) -> i32 {
    let months =
        |year_month: YearMonth| year_month.year * 12 + year_month.month.number_from_month() as i32;
    months(end) - months(start) + 1
}

fn to_end_sort_key(end: Option<YearMonth>) -> (bool, Option<YearMonth>) {
    (end.is_none(), end)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::RwLock;

    use chrono::Month;
    use ulid::Ulid;

    use super::*;
    use crate::domain::project::project_id::ProjectId;
    use crate::domain::project::project_kind::{Personal, Professional};
    use crate::domain::technology::category::Category;

    fn build_year_month(year: i32, month: Month) -> YearMonth {
        YearMonth { year, month }
    }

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

    fn build_project<K: ProjectKind>(
        n: u128,
        start: YearMonth,
        end: Option<YearMonth>,
        publication: Publication,
        technologies: &[u128],
        kind: K,
    ) -> Project<K> {
        Project::new(
            ProjectId::from(Ulid::from(n)),
            format!("案件{n}"),
            format!("案件{n}の説明"),
            Period::from_dates(start, end).unwrap(),
            technologies
                .iter()
                .map(|n| build_technology_id(*n))
                .collect(),
            publication,
            kind,
        )
    }

    fn build_professional(
        n: u128,
        start: YearMonth,
        end: Option<YearMonth>,
        publication: Publication,
    ) -> AnyProject {
        AnyProject::Professional(build_project(n, start, end, publication, &[], Professional))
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

    fn get_titles(timeline: &Timeline) -> Vec<&str> {
        timeline
            .items
            .iter()
            .map(|item| item.title.as_str())
            .collect()
    }

    #[test]
    fn get_timeline_returns_published_project_when_published() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2025, Month::March),
                Some(build_year_month(2025, Month::September)),
                Publication::Published,
            )],
            vec![],
        );

        let result = get_timeline(&db);

        let [item] = result.items.as_slice() else {
            panic!("expected one item");
        };
        assert_eq!(item.title, "案件1");
        assert_eq!(item.description, "案件1の説明");
        assert_eq!(item.start, build_year_month(2025, Month::March));
        assert_eq!(item.end, Some(build_year_month(2025, Month::September)));
    }

    #[test]
    fn get_timeline_excludes_project_when_unpublished() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Unpublished,
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::RemovedUpstream,
                ),
            ],
            vec![],
        );

        let result = get_timeline(&db);

        assert!(result.items.is_empty());
    }

    #[test]
    fn get_timeline_returns_none_end_when_ongoing() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2026, Month::January),
                None,
                Publication::Published,
            )],
            vec![],
        );

        let result = get_timeline(&db);

        assert_eq!(result.items[0].end, None);
    }

    #[test]
    fn get_timeline_includes_personal_project_when_published() {
        let personal = AnyProject::Personal(build_project(
            1,
            build_year_month(2026, Month::July),
            None,
            Publication::Published,
            &[],
            Personal { work: None },
        ));
        let db = build_db(vec![personal], vec![]);

        let result = get_timeline(&db);

        assert_eq!(get_titles(&result), ["案件1"]);
    }

    #[test]
    fn get_timeline_excludes_personal_project_when_unpublished() {
        let personal = AnyProject::Personal(build_project(
            1,
            build_year_month(2026, Month::July),
            None,
            Publication::Unpublished,
            &[],
            Personal { work: None },
        ));
        let db = build_db(vec![personal], vec![]);

        let result = get_timeline(&db);

        assert!(result.items.is_empty());
    }

    #[test]
    fn get_timeline_sorts_newest_start_first_when_starts_differ() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2023, Month::July),
                    None,
                    Publication::Published,
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::August),
                    None,
                    Publication::Published,
                ),
                build_professional(
                    3,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Published,
                ),
            ],
            vec![],
        );

        let result = get_timeline(&db);

        assert_eq!(get_titles(&result), ["案件2", "案件3", "案件1"]);
    }

    #[test]
    fn get_timeline_puts_ongoing_first_when_starts_are_equal() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::March),
                    Some(build_year_month(2025, Month::September)),
                    Publication::Published,
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Published,
                ),
            ],
            vec![],
        );

        let result = get_timeline(&db);

        assert_eq!(get_titles(&result), ["案件2", "案件1"]);
    }

    #[test]
    fn get_timeline_puts_later_end_first_when_starts_are_equal() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::March),
                    Some(build_year_month(2025, Month::May)),
                    Publication::Published,
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::March),
                    Some(build_year_month(2025, Month::September)),
                    Publication::Published,
                ),
            ],
            vec![],
        );

        let result = get_timeline(&db);

        assert_eq!(get_titles(&result), ["案件2", "案件1"]);
    }

    #[test]
    fn get_timeline_sorts_technology_names_when_project_has_several() {
        let with_stack = AnyProject::Professional(build_project(
            1,
            build_year_month(2025, Month::March),
            None,
            Publication::Published,
            &[10, 11, 12],
            Professional,
        ));
        let db = build_db(
            vec![with_stack],
            vec![
                build_technology(10, "TypeScript"),
                build_technology(11, "Go"),
                build_technology(12, "React"),
            ],
        );

        let result = get_timeline(&db);

        assert_eq!(result.items[0].technologies, ["Go", "React", "TypeScript"]);
    }

    #[test]
    fn get_timeline_skips_technology_when_not_registered() {
        let with_stack = AnyProject::Professional(build_project(
            1,
            build_year_month(2025, Month::March),
            None,
            Publication::Published,
            &[10, 99],
            Professional,
        ));
        let db = build_db(vec![with_stack], vec![build_technology(10, "Go")]);

        let result = get_timeline(&db);

        assert_eq!(result.items[0].technologies, ["Go"]);
    }

    #[test]
    fn get_timeline_counts_both_end_months_when_period_is_within_a_year() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2025, Month::March),
                Some(build_year_month(2025, Month::September)),
                Publication::Published,
            )],
            vec![],
        );

        let result = get_timeline(&db);

        let [item] = result.items.as_slice() else {
            panic!("expected one item");
        };
        assert_eq!(item.length_in_months, Some(7));
    }

    #[test]
    fn get_timeline_counts_months_across_years_when_period_spans_years() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2023, Month::November),
                Some(build_year_month(2025, Month::February)),
                Publication::Published,
            )],
            vec![],
        );

        let result = get_timeline(&db);

        let [item] = result.items.as_slice() else {
            panic!("expected one item");
        };
        assert_eq!(item.length_in_months, Some(16));
    }

    #[test]
    fn get_timeline_returns_no_length_when_ongoing() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2026, Month::July),
                None,
                Publication::Published,
            )],
            vec![],
        );

        let result = get_timeline(&db);

        let [item] = result.items.as_slice() else {
            panic!("expected one item");
        };
        assert_eq!(item.length_in_months, None);
    }
}
