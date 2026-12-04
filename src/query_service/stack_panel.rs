use std::collections::HashMap;
use std::sync::PoisonError;

use crate::domain::project::AnyProject;
use crate::domain::project::period::Period;
use crate::domain::project::publication::Publication;
use crate::domain::project::year_month::YearMonth;
use crate::domain::technology::category::Category;
use crate::domain::technology::technology_id::TechnologyId;
use crate::infrastructure::in_memory_db::InMemoryDb;

pub struct StackPanel {
    pub categories: Vec<StackPanelCategory>,
}

pub struct StackPanelCategory {
    pub category: Category,
    pub rows: Vec<StackPanelRow>,
}

pub struct StackPanelRow {
    pub name: String,
    pub count: usize,
}

const CATEGORIES: [Category; 5] = [
    Category::Language,
    Category::Framework,
    Category::Database,
    Category::Infrastructure,
    Category::BusinessTool,
];

struct Usage {
    count: usize,
    last_used: (bool, YearMonth),
    first_used: YearMonth,
}

pub fn get_stack_panel(db: &InMemoryDb) -> impl Fn() -> StackPanel {
    || {
        let projects = db.projects.read().unwrap_or_else(PoisonError::into_inner);
        let mut usages: HashMap<TechnologyId, Usage> = HashMap::new();
        for project in projects.values() {
            let (publication, period, tech_stack) = match project {
                AnyProject::Professional(project) => {
                    (project.publication, &project.period, &project.tech_stack)
                }
                AnyProject::Personal(project) => {
                    (project.publication, &project.period, &project.tech_stack)
                }
            };
            if publication != Publication::Published {
                continue;
            }
            let (start, last) = match *period {
                Period::Past { start, end } => (start, (false, end)),
                Period::Ongoing { start } => (start, (true, start)),
            };
            for id in tech_stack {
                let usage = usages.entry(*id).or_insert(Usage {
                    count: 0,
                    last_used: last,
                    first_used: start,
                });
                usage.count += 1;
                usage.last_used = usage.last_used.max(last);
                usage.first_used = usage.first_used.min(start);
            }
        }
        let categories = CATEGORIES
            .iter()
            .map(|category| {
                let mut ranked: Vec<(&str, &Usage)> = usages
                    .iter()
                    .filter_map(|(id, usage)| {
                        db.technologies
                            .get(id)
                            .filter(|technology| technology.category == *category)
                            .map(|technology| (technology.name.as_str(), usage))
                    })
                    .collect();
                ranked.sort_by(|(a_name, a), (b_name, b)| {
                    b.count
                        .cmp(&a.count)
                        .then_with(|| b.last_used.cmp(&a.last_used))
                        .then_with(|| b.first_used.cmp(&a.first_used))
                        .then_with(|| a_name.cmp(b_name))
                });
                StackPanelCategory {
                    category: *category,
                    rows: ranked
                        .into_iter()
                        .map(|(name, usage)| StackPanelRow {
                            name: name.to_string(),
                            count: usage.count,
                        })
                        .collect(),
                }
            })
            .collect();
        StackPanel { categories }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::RwLock;

    use chrono::Month;
    use ulid::Ulid;

    use super::*;
    use crate::domain::project::Project;
    use crate::domain::project::project_id::ProjectId;
    use crate::domain::project::project_kind::{Personal, Professional};
    use crate::domain::technology::Technology;

    fn build_year_month(year: i32, month: Month) -> YearMonth {
        YearMonth { year, month }
    }

    fn build_technology_id(n: u128) -> TechnologyId {
        TechnologyId::from(Ulid::from(n))
    }

    fn build_technology(n: u128, name: &str, category: Category) -> Technology {
        Technology {
            id: build_technology_id(n),
            name: name.to_string(),
            category,
        }
    }

    fn build_professional(
        n: u128,
        start: YearMonth,
        end: Option<YearMonth>,
        publication: Publication,
        technologies: &[u128],
    ) -> AnyProject {
        AnyProject::Professional(Project::new(
            ProjectId::from(Ulid::from(n)),
            format!("案件{n}"),
            String::new(),
            Period::from_dates(start, end).unwrap(),
            technologies
                .iter()
                .map(|n| build_technology_id(*n))
                .collect(),
            publication,
            Professional,
        ))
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

    fn get_rows(panel: &StackPanel, category: Category) -> Vec<(&str, usize)> {
        panel
            .categories
            .iter()
            .find(|group| group.category == category)
            .map(|group| {
                group
                    .rows
                    .iter()
                    .map(|row| (row.name.as_str(), row.count))
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn get_stack_panel_lists_five_categories_in_order_when_no_projects() {
        let db = build_db(vec![], vec![]);
        let query = get_stack_panel(&db);

        let result = query();

        let categories: Vec<Category> = result
            .categories
            .iter()
            .map(|group| group.category)
            .collect();
        assert_eq!(categories, CATEGORIES);
    }

    #[test]
    fn get_stack_panel_counts_projects_when_technology_is_shared() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Published,
                    &[10],
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::August),
                    None,
                    Publication::Published,
                    &[10],
                ),
            ],
            vec![build_technology(10, "TypeScript", Category::Language)],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(get_rows(&result, Category::Language), [("TypeScript", 2)]);
    }

    #[test]
    fn get_stack_panel_ignores_project_when_unpublished() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Published,
                    &[10],
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Unpublished,
                    &[10, 11],
                ),
            ],
            vec![
                build_technology(10, "TypeScript", Category::Language),
                build_technology(11, "Go", Category::Language),
            ],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(get_rows(&result, Category::Language), [("TypeScript", 1)]);
    }

    #[test]
    fn get_stack_panel_puts_technology_in_its_category_when_categories_differ() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2025, Month::March),
                None,
                Publication::Published,
                &[10, 11],
            )],
            vec![
                build_technology(10, "TypeScript", Category::Language),
                build_technology(11, "MySQL", Category::Database),
            ],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(get_rows(&result, Category::Language), [("TypeScript", 1)]);
        assert_eq!(get_rows(&result, Category::Database), [("MySQL", 1)]);
    }

    #[test]
    fn get_stack_panel_orders_by_count_when_counts_differ() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2023, Month::July),
                    Some(build_year_month(2023, Month::July)),
                    Publication::Published,
                    &[10, 11],
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::March),
                    Some(build_year_month(2025, Month::September)),
                    Publication::Published,
                    &[11],
                ),
            ],
            vec![
                build_technology(10, "Go", Category::Language),
                build_technology(11, "TypeScript", Category::Language),
            ],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(
            get_rows(&result, Category::Language),
            [("TypeScript", 2), ("Go", 1)]
        );
    }

    #[test]
    fn get_stack_panel_orders_by_last_used_when_counts_are_equal() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2023, Month::July),
                    Some(build_year_month(2023, Month::July)),
                    Publication::Published,
                    &[10],
                ),
                build_professional(
                    2,
                    build_year_month(2023, Month::July),
                    Some(build_year_month(2025, Month::September)),
                    Publication::Published,
                    &[11],
                ),
                build_professional(
                    3,
                    build_year_month(2023, Month::July),
                    None,
                    Publication::Published,
                    &[12],
                ),
            ],
            vec![
                build_technology(10, "A", Category::Language),
                build_technology(11, "B", Category::Language),
                build_technology(12, "C", Category::Language),
            ],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(
            get_rows(&result, Category::Language),
            [("C", 1), ("B", 1), ("A", 1)]
        );
    }

    #[test]
    fn get_stack_panel_keeps_latest_end_when_later_project_ends_earlier() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Published,
                    &[10],
                ),
                build_professional(
                    2,
                    build_year_month(2023, Month::July),
                    Some(build_year_month(2023, Month::July)),
                    Publication::Published,
                    &[10],
                ),
                build_professional(
                    3,
                    build_year_month(2025, Month::March),
                    Some(build_year_month(2025, Month::September)),
                    Publication::Published,
                    &[11, 11],
                ),
                build_professional(
                    4,
                    build_year_month(2023, Month::July),
                    Some(build_year_month(2023, Month::July)),
                    Publication::Published,
                    &[11],
                ),
            ],
            vec![
                build_technology(10, "A", Category::Language),
                build_technology(11, "B", Category::Language),
            ],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(get_rows(&result, Category::Language), [("A", 2), ("B", 2)]);
    }

    #[test]
    fn get_stack_panel_orders_by_first_used_when_last_used_is_equal() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2023, Month::July),
                    Some(build_year_month(2025, Month::September)),
                    Publication::Published,
                    &[10],
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::March),
                    Some(build_year_month(2025, Month::September)),
                    Publication::Published,
                    &[11],
                ),
            ],
            vec![
                build_technology(10, "A", Category::Language),
                build_technology(11, "B", Category::Language),
            ],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(get_rows(&result, Category::Language), [("B", 1), ("A", 1)]);
    }

    #[test]
    fn get_stack_panel_orders_by_name_when_usage_is_equal() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2025, Month::March),
                None,
                Publication::Published,
                &[10, 11],
            )],
            vec![
                build_technology(10, "TypeScript", Category::Language),
                build_technology(11, "Go", Category::Language),
            ],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(
            get_rows(&result, Category::Language),
            [("Go", 1), ("TypeScript", 1)]
        );
    }

    #[test]
    fn get_stack_panel_counts_personal_project_when_published() {
        let personal = AnyProject::Personal(Project::new(
            ProjectId::from(Ulid::from(1)),
            String::new(),
            String::new(),
            Period::from_dates(build_year_month(2026, Month::July), None).unwrap(),
            [build_technology_id(10)].into_iter().collect(),
            Publication::Published,
            Personal { work: None },
        ));
        let db = build_db(
            vec![personal],
            vec![build_technology(10, "Rust", Category::Language)],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(get_rows(&result, Category::Language), [("Rust", 1)]);
    }

    #[test]
    fn get_stack_panel_skips_technology_when_not_registered() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2025, Month::March),
                None,
                Publication::Published,
                &[10, 99],
            )],
            vec![build_technology(10, "Go", Category::Language)],
        );
        let query = get_stack_panel(&db);

        let result = query();

        assert_eq!(get_rows(&result, Category::Language), [("Go", 1)]);
    }
}
