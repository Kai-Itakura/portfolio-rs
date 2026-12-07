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
    /// ゲージのマスの数。全カテゴリで共通
    pub gauge_size: usize,
}

pub struct StackPanelCategory {
    pub name: &'static str,
    pub rows: Vec<StackPanelRow>,
}

pub struct StackPanelRow {
    pub name: String,
    pub count: usize,
    /// 点けるマスの数。全カテゴリで最も多い件数を `gauge_size` マスとし、切り上げる
    pub gauge: usize,
}

const GAUGE_SIZE: usize = 7;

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

pub fn get_stack_panel(db: &InMemoryDb) -> StackPanel {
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
    let max_count = usages
        .iter()
        .filter(|(id, _)| db.technologies.contains_key(id))
        .map(|(_, usage)| usage.count)
        .max()
        .unwrap_or(0);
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
                name: to_category_name(*category),
                rows: ranked
                    .into_iter()
                    .map(|(name, usage)| StackPanelRow {
                        name: name.to_string(),
                        count: usage.count,
                        gauge: to_gauge(usage.count, max_count),
                    })
                    .collect(),
            }
        })
        .collect();
    StackPanel {
        categories,
        gauge_size: GAUGE_SIZE,
    }
}

fn to_category_name(category: Category) -> &'static str {
    match category {
        Category::Language => "言語",
        Category::Framework => "ライブラリ・フレームワーク",
        Category::Database => "DB",
        Category::Infrastructure => "インフラ・開発ツール",
        Category::BusinessTool => "業務ツール",
    }
}

/// 行がある技術だけに呼ぶので、`max_count` は 1 以上
fn to_gauge(count: usize, max_count: usize) -> usize {
    (count * GAUGE_SIZE).div_ceil(max_count)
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

    fn get_rows<'a>(panel: &'a StackPanel, category: &str) -> Vec<(&'a str, usize)> {
        panel
            .categories
            .iter()
            .find(|group| group.name == category)
            .map(|group| {
                group
                    .rows
                    .iter()
                    .map(|row| (row.name.as_str(), row.count))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn get_gauges<'a>(panel: &'a StackPanel, category: &str) -> Vec<(&'a str, usize)> {
        panel
            .categories
            .iter()
            .find(|group| group.name == category)
            .map(|group| {
                group
                    .rows
                    .iter()
                    .map(|row| (row.name.as_str(), row.gauge))
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn categories_lists_every_category_in_display_order_when_compared_with_all_variants() {
        let expected = [
            Category::Language,
            Category::Framework,
            Category::Database,
            Category::Infrastructure,
            Category::BusinessTool,
        ];
        // `match` は全バリアントを書かないとコンパイルできないので、`Category` に
        // バリアントを足すとここで止まる。足したバリアントは `expected` と `CATEGORIES` にも入れること
        for category in expected {
            match category {
                Category::Language
                | Category::Framework
                | Category::Database
                | Category::Infrastructure
                | Category::BusinessTool => {}
            }
        }

        assert_eq!(CATEGORIES, expected);
    }

    #[test]
    fn get_stack_panel_lists_five_categories_in_order_when_no_projects() {
        let db = build_db(vec![], vec![]);

        let result = get_stack_panel(&db);

        let categories: Vec<&str> = result.categories.iter().map(|group| group.name).collect();
        assert_eq!(
            categories,
            [
                "言語",
                "ライブラリ・フレームワーク",
                "DB",
                "インフラ・開発ツール",
                "業務ツール"
            ]
        );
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("TypeScript", 2)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("TypeScript", 1)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("TypeScript", 1)]);
        assert_eq!(get_rows(&result, "DB"), [("MySQL", 1)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("TypeScript", 2), ("Go", 1)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("C", 1), ("B", 1), ("A", 1)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("A", 2), ("B", 2)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("B", 1), ("A", 1)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("Go", 1), ("TypeScript", 1)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("Rust", 1)]);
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

        let result = get_stack_panel(&db);

        assert_eq!(get_rows(&result, "言語"), [("Go", 1)]);
    }

    #[test]
    fn get_stack_panel_rounds_up_gauge_when_count_is_below_max() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::January),
                    None,
                    Publication::Published,
                    &[10, 11],
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::February),
                    None,
                    Publication::Published,
                    &[10],
                ),
                build_professional(
                    3,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Published,
                    &[10],
                ),
            ],
            vec![
                build_technology(10, "TypeScript", Category::Language),
                build_technology(11, "MySQL", Category::Database),
            ],
        );

        let result = get_stack_panel(&db);

        assert_eq!(result.gauge_size, 7);
        assert_eq!(get_gauges(&result, "言語"), [("TypeScript", 7)]);
        assert_eq!(get_gauges(&result, "DB"), [("MySQL", 3)]);
    }

    #[test]
    fn get_stack_panel_ignores_unregistered_technology_when_finding_max_count() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::January),
                    None,
                    Publication::Published,
                    &[10, 99],
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::February),
                    None,
                    Publication::Published,
                    &[99],
                ),
            ],
            vec![build_technology(10, "TypeScript", Category::Language)],
        );

        let result = get_stack_panel(&db);

        assert_eq!(get_gauges(&result, "言語"), [("TypeScript", 7)]);
    }
}
