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

/// DB から読んだ公開中の案件 1 件分
struct StackPanelProjectRow {
    start: YearMonth,
    end: Option<YearMonth>,
    /// 個人開発なら `true`。個人開発の期間は並び順に使わない
    is_personal: bool,
    technology_ids: Vec<TechnologyId>,
}

/// DB から読んだ技術 1 件分
struct StackPanelTechnologyRow {
    id: TechnologyId,
    name: String,
    category: Category,
}

/// 1 つの技術が、公開中の案件でどう使われたか
struct Usage {
    count: usize,
    /// 継続中なら `(true, 開始)`、終わっていれば `(false, 終了)`。大きいほど最近。
    /// 実務の案件だけから決める。個人開発でしか使っていなければ `None` で、どの時期よりも古い
    last_used: Option<(bool, YearMonth)>,
    /// 実務の案件だけから決める。個人開発でしか使っていなければ `None` で、どの時期よりも古い
    first_used: Option<YearMonth>,
}

/// 案件で使われた、登録済みの技術
struct UsedTechnology {
    name: String,
    category: Category,
    usage: Usage,
}

pub fn get_stack_panel(db: &InMemoryDb) -> StackPanel {
    let projects = fetch_published_projects(db);
    let technologies = fetch_technologies(db);
    to_stack_panel(&projects, technologies)
}

fn fetch_published_projects(db: &InMemoryDb) -> Vec<StackPanelProjectRow> {
    let projects = db.projects.read().unwrap_or_else(PoisonError::into_inner);
    projects
        .values()
        .filter_map(|project| {
            let (publication, period, tech_stack, is_personal) = match project {
                AnyProject::Professional(project) => (
                    project.publication,
                    &project.period,
                    &project.tech_stack,
                    false,
                ),
                AnyProject::Personal(project) => (
                    project.publication,
                    &project.period,
                    &project.tech_stack,
                    true,
                ),
            };
            if publication != Publication::Published {
                return None;
            }
            let (start, end) = match *period {
                Period::Past { start, end, .. } => (start, Some(end)),
                Period::Ongoing { start } => (start, None),
            };
            Some(StackPanelProjectRow {
                start,
                end,
                is_personal,
                technology_ids: tech_stack.iter().copied().collect(),
            })
        })
        .collect()
}

fn fetch_technologies(db: &InMemoryDb) -> Vec<StackPanelTechnologyRow> {
    db.technologies
        .values()
        .map(|technology| StackPanelTechnologyRow {
            id: technology.id,
            name: technology.name.clone(),
            category: technology.category,
        })
        .collect()
}

fn to_stack_panel(
    projects: &[StackPanelProjectRow],
    technologies: Vec<StackPanelTechnologyRow>,
) -> StackPanel {
    let usages = count_usages(projects);
    let used = join_usages(technologies, usages);
    let max_count = get_max_count(&used);
    StackPanel {
        categories: CATEGORIES
            .iter()
            .map(|category| to_stack_panel_category(*category, &used, max_count))
            .collect(),
        gauge_size: GAUGE_SIZE,
    }
}

/// 技術ごとに、使った案件の数と、最初・最後に使った時期をまとめる。
/// 個人開発は件数にだけ数え、時期には使わない
fn count_usages(projects: &[StackPanelProjectRow]) -> HashMap<TechnologyId, Usage> {
    let mut usages: HashMap<TechnologyId, Usage> = HashMap::new();
    for project in projects {
        let last_used = to_last_used(project.start, project.end);
        for id in &project.technology_ids {
            let usage = usages.entry(*id).or_insert(Usage {
                count: 0,
                last_used: None,
                first_used: None,
            });
            usage.count += 1;
            if project.is_personal {
                continue;
            }
            usage.last_used = usage.last_used.max(Some(last_used));
            usage.first_used = Some(match usage.first_used {
                Some(first_used) => first_used.min(project.start),
                None => project.start,
            });
        }
    }
    usages
}

fn to_last_used(start: YearMonth, end: Option<YearMonth>) -> (bool, YearMonth) {
    match end {
        Some(end) => (false, end),
        None => (true, start),
    }
}

/// 技術に使われ方を付ける。使われていない技術と、登録されていない技術の使われ方は落ちる
fn join_usages(
    technologies: Vec<StackPanelTechnologyRow>,
    mut usages: HashMap<TechnologyId, Usage>,
) -> Vec<UsedTechnology> {
    technologies
        .into_iter()
        .filter_map(|technology| {
            usages.remove(&technology.id).map(|usage| UsedTechnology {
                name: technology.name,
                category: technology.category,
                usage,
            })
        })
        .collect()
}

/// 全カテゴリで最も多い件数。技術が 1 つも無ければ 0
fn get_max_count(used: &[UsedTechnology]) -> usize {
    used.iter()
        .map(|technology| technology.usage.count)
        .max()
        .unwrap_or(0)
}

fn to_stack_panel_category(
    category: Category,
    used: &[UsedTechnology],
    max_count: usize,
) -> StackPanelCategory {
    let in_category = used
        .iter()
        .filter(|technology| technology.category == category)
        .collect();
    StackPanelCategory {
        name: to_category_name(category),
        rows: rank_used_technologies(in_category)
            .into_iter()
            .map(|technology| to_stack_panel_row(technology, max_count))
            .collect(),
    }
}

/// 件数が多い順 → 最後に使った時期が新しい順 → 最初に使った時期が新しい順 → 名前順。
/// 時期の比べ方では、個人開発でしか使っていない技術（`None`）が最も古い
fn rank_used_technologies(mut used: Vec<&UsedTechnology>) -> Vec<&UsedTechnology> {
    used.sort_by(|a, b| {
        b.usage
            .count
            .cmp(&a.usage.count)
            .then_with(|| b.usage.last_used.cmp(&a.usage.last_used))
            .then_with(|| b.usage.first_used.cmp(&a.usage.first_used))
            .then_with(|| a.name.cmp(&b.name))
    });
    used
}

fn to_stack_panel_row(technology: &UsedTechnology, max_count: usize) -> StackPanelRow {
    StackPanelRow {
        name: technology.name.clone(),
        count: technology.usage.count,
        gauge: to_gauge(technology.usage.count, max_count),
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

    fn build_project_row(
        start: YearMonth,
        end: Option<YearMonth>,
        technologies: &[u128],
    ) -> StackPanelProjectRow {
        StackPanelProjectRow {
            start,
            end,
            is_personal: false,
            technology_ids: technologies
                .iter()
                .map(|n| build_technology_id(*n))
                .collect(),
        }
    }

    fn build_personal_project_row(
        start: YearMonth,
        end: Option<YearMonth>,
        technologies: &[u128],
    ) -> StackPanelProjectRow {
        StackPanelProjectRow {
            is_personal: true,
            ..build_project_row(start, end, technologies)
        }
    }

    fn build_technology_row(n: u128, name: &str) -> StackPanelTechnologyRow {
        StackPanelTechnologyRow {
            id: build_technology_id(n),
            name: name.to_string(),
            category: Category::Language,
        }
    }

    fn build_usage(count: usize, last_used: (bool, YearMonth), first_used: YearMonth) -> Usage {
        Usage {
            count,
            last_used: Some(last_used),
            first_used: Some(first_used),
        }
    }

    /// 個人開発でしか使っていない技術の使われ方
    fn build_personal_only_usage(count: usize) -> Usage {
        Usage {
            count,
            last_used: None,
            first_used: None,
        }
    }

    fn build_used(name: &str, category: Category, usage: Usage) -> UsedTechnology {
        UsedTechnology {
            name: name.to_string(),
            category,
            usage,
        }
    }

    /// 件数と時期がすべて同じ使われ方。順位を名前だけで決めたいときに使う
    fn build_same_usage() -> Usage {
        build_usage(
            1,
            (false, build_year_month(2025, Month::September)),
            build_year_month(2025, Month::March),
        )
    }

    fn get_rows<'a>(panel: &'a StackPanel, category: &str) -> Vec<(&'a str, usize, usize)> {
        panel
            .categories
            .iter()
            .find(|group| group.name == category)
            .map(|group| {
                group
                    .rows
                    .iter()
                    .map(|row| (row.name.as_str(), row.count, row.gauge))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn get_names<'a>(used: &[&'a UsedTechnology]) -> Vec<&'a str> {
        used.iter()
            .map(|technology| technology.name.as_str())
            .collect()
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
    fn get_stack_panel_returns_rows_with_gauges_when_db_has_projects() {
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
        assert_eq!(get_rows(&result, "言語"), [("TypeScript", 3, 7)]);
        assert_eq!(get_rows(&result, "DB"), [("MySQL", 1, 3)]);
    }

    #[test]
    fn fetch_published_projects_returns_project_when_published() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2025, Month::March),
                Some(build_year_month(2025, Month::September)),
                Publication::Published,
                &[10],
            )],
            vec![],
        );

        let result = fetch_published_projects(&db);

        let [row] = result.as_slice() else {
            panic!("expected one row");
        };
        assert_eq!(row.start, build_year_month(2025, Month::March));
        assert_eq!(row.end, Some(build_year_month(2025, Month::September)));
        assert_eq!(row.technology_ids, [build_technology_id(10)]);
        assert!(!row.is_personal);
    }

    #[test]
    fn fetch_published_projects_returns_none_end_when_ongoing() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2026, Month::January),
                None,
                Publication::Published,
                &[],
            )],
            vec![],
        );

        let result = fetch_published_projects(&db);

        assert_eq!(result[0].end, None);
    }

    #[test]
    fn fetch_published_projects_excludes_project_when_unpublished() {
        let db = build_db(
            vec![
                build_professional(
                    1,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Unpublished,
                    &[10],
                ),
                build_professional(
                    2,
                    build_year_month(2025, Month::March),
                    None,
                    Publication::RemovedUpstream,
                    &[10],
                ),
            ],
            vec![],
        );

        let result = fetch_published_projects(&db);

        assert!(result.is_empty());
    }

    #[test]
    fn fetch_published_projects_includes_personal_project_when_published() {
        let personal = AnyProject::Personal(Project::new(
            ProjectId::from(Ulid::from(1)),
            String::new(),
            String::new(),
            Period::from_dates(build_year_month(2026, Month::July), None).unwrap(),
            [build_technology_id(10)].into_iter().collect(),
            Publication::Published,
            Personal { work: None },
        ));
        let db = build_db(vec![personal], vec![]);

        let result = fetch_published_projects(&db);

        assert_eq!(result.len(), 1);
        assert!(result[0].is_personal);
    }

    #[test]
    fn fetch_technologies_returns_every_technology_when_registered() {
        let db = build_db(
            vec![],
            vec![
                build_technology(10, "Go", Category::Language),
                build_technology(11, "MySQL", Category::Database),
            ],
        );

        let result = fetch_technologies(&db);

        let mut names: Vec<&str> = result.iter().map(|row| row.name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["Go", "MySQL"]);
    }

    #[test]
    fn count_usages_counts_projects_when_technology_is_shared() {
        let projects = [
            build_project_row(build_year_month(2025, Month::March), None, &[10]),
            build_project_row(build_year_month(2025, Month::August), None, &[10]),
        ];

        let result = count_usages(&projects);

        assert_eq!(result[&build_technology_id(10)].count, 2);
    }

    #[test]
    fn count_usages_keeps_latest_use_when_later_project_ends_earlier() {
        let projects = [
            build_project_row(build_year_month(2025, Month::March), None, &[10]),
            build_project_row(
                build_year_month(2023, Month::July),
                Some(build_year_month(2023, Month::July)),
                &[10],
            ),
        ];

        let result = count_usages(&projects);

        assert_eq!(
            result[&build_technology_id(10)].last_used,
            Some((true, build_year_month(2025, Month::March)))
        );
    }

    #[test]
    fn count_usages_keeps_earliest_start_when_later_project_starts_earlier() {
        let projects = [
            build_project_row(build_year_month(2025, Month::March), None, &[10]),
            build_project_row(
                build_year_month(2023, Month::July),
                Some(build_year_month(2023, Month::July)),
                &[10],
            ),
        ];

        let result = count_usages(&projects);

        assert_eq!(
            result[&build_technology_id(10)].first_used,
            Some(build_year_month(2023, Month::July))
        );
    }

    #[test]
    fn count_usages_counts_personal_project_when_technology_is_shared() {
        let projects = [
            build_project_row(build_year_month(2025, Month::March), None, &[10]),
            build_personal_project_row(build_year_month(2026, Month::July), None, &[10]),
        ];

        let result = count_usages(&projects);

        assert_eq!(result[&build_technology_id(10)].count, 2);
    }

    #[test]
    fn count_usages_keeps_professional_dates_when_personal_project_is_newer() {
        let projects = [
            build_project_row(
                build_year_month(2023, Month::July),
                Some(build_year_month(2023, Month::December)),
                &[10],
            ),
            build_personal_project_row(build_year_month(2026, Month::July), None, &[10]),
        ];

        let result = count_usages(&projects);

        let usage = &result[&build_technology_id(10)];
        assert_eq!(
            usage.last_used,
            Some((false, build_year_month(2023, Month::December)))
        );
        assert_eq!(usage.first_used, Some(build_year_month(2023, Month::July)));
    }

    #[test]
    fn count_usages_returns_no_dates_when_only_personal_projects_use_technology() {
        let projects = [build_personal_project_row(
            build_year_month(2026, Month::July),
            None,
            &[10],
        )];

        let result = count_usages(&projects);

        let usage = &result[&build_technology_id(10)];
        assert_eq!(usage.count, 1);
        assert_eq!(usage.last_used, None);
        assert_eq!(usage.first_used, None);
    }

    #[test]
    fn to_last_used_returns_end_when_project_has_ended() {
        let start = build_year_month(2025, Month::March);
        let end = Some(build_year_month(2025, Month::September));

        let result = to_last_used(start, end);

        assert_eq!(result, (false, build_year_month(2025, Month::September)));
    }

    #[test]
    fn to_last_used_ranks_above_any_end_when_ongoing() {
        let start = build_year_month(2020, Month::January);
        let end = None;

        let result = to_last_used(start, end);

        assert!(result > (false, build_year_month(2099, Month::December)));
    }

    #[test]
    fn join_usages_drops_usage_when_technology_is_not_registered() {
        let technologies = vec![build_technology_row(10, "Go")];
        let usages = HashMap::from([
            (build_technology_id(10), build_same_usage()),
            (build_technology_id(99), build_same_usage()),
        ]);

        let result = join_usages(technologies, usages);

        let names: Vec<&str> = result.iter().map(|used| used.name.as_str()).collect();
        assert_eq!(names, ["Go"]);
    }

    #[test]
    fn join_usages_drops_technology_when_not_used() {
        let technologies = vec![
            build_technology_row(10, "Go"),
            build_technology_row(11, "Rust"),
        ];
        let usages = HashMap::from([(build_technology_id(10), build_same_usage())]);

        let result = join_usages(technologies, usages);

        let names: Vec<&str> = result.iter().map(|used| used.name.as_str()).collect();
        assert_eq!(names, ["Go"]);
    }

    #[test]
    fn get_max_count_returns_largest_count_when_categories_differ() {
        let used = [
            build_used(
                "Go",
                Category::Language,
                build_usage(
                    2,
                    (true, build_year_month(2025, Month::March)),
                    build_year_month(2025, Month::March),
                ),
            ),
            build_used(
                "MySQL",
                Category::Database,
                build_usage(
                    5,
                    (true, build_year_month(2025, Month::March)),
                    build_year_month(2025, Month::March),
                ),
            ),
        ];

        let result = get_max_count(&used);

        assert_eq!(result, 5);
    }

    #[test]
    fn get_max_count_returns_zero_when_nothing_is_used() {
        let used = [];

        let result = get_max_count(&used);

        assert_eq!(result, 0);
    }

    #[test]
    fn to_stack_panel_category_keeps_only_its_category_when_categories_differ() {
        let used = [
            build_used("Go", Category::Language, build_same_usage()),
            build_used("MySQL", Category::Database, build_same_usage()),
        ];
        let category = Category::Database;
        let max_count = 1;

        let result = to_stack_panel_category(category, &used, max_count);

        let names: Vec<&str> = result.rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(result.name, "DB");
        assert_eq!(names, ["MySQL"]);
    }

    #[test]
    fn rank_used_technologies_orders_by_count_when_counts_differ() {
        let go = build_used(
            "Go",
            Category::Language,
            build_usage(
                1,
                (false, build_year_month(2023, Month::July)),
                build_year_month(2023, Month::July),
            ),
        );
        let typescript = build_used(
            "TypeScript",
            Category::Language,
            build_usage(
                2,
                (false, build_year_month(2023, Month::July)),
                build_year_month(2023, Month::July),
            ),
        );

        let result = rank_used_technologies(vec![&go, &typescript]);

        assert_eq!(get_names(&result), ["TypeScript", "Go"]);
    }

    #[test]
    fn rank_used_technologies_orders_by_last_used_when_counts_are_equal() {
        let first_used = build_year_month(2023, Month::July);
        let ended_early = build_used(
            "A",
            Category::Language,
            build_usage(1, (false, build_year_month(2023, Month::July)), first_used),
        );
        let ended_late = build_used(
            "B",
            Category::Language,
            build_usage(
                1,
                (false, build_year_month(2025, Month::September)),
                first_used,
            ),
        );
        let ongoing = build_used(
            "C",
            Category::Language,
            build_usage(1, (true, build_year_month(2023, Month::July)), first_used),
        );

        let result = rank_used_technologies(vec![&ended_early, &ended_late, &ongoing]);

        assert_eq!(get_names(&result), ["C", "B", "A"]);
    }

    #[test]
    fn rank_used_technologies_orders_by_first_used_when_last_used_is_equal() {
        let last_used = (false, build_year_month(2025, Month::September));
        let started_early = build_used(
            "A",
            Category::Language,
            build_usage(1, last_used, build_year_month(2023, Month::July)),
        );
        let started_late = build_used(
            "B",
            Category::Language,
            build_usage(1, last_used, build_year_month(2025, Month::March)),
        );

        let result = rank_used_technologies(vec![&started_early, &started_late]);

        assert_eq!(get_names(&result), ["B", "A"]);
    }

    #[test]
    fn rank_used_technologies_puts_personal_only_last_when_counts_are_equal() {
        let personal_only = build_used("A", Category::Language, build_personal_only_usage(1));
        let professional = build_used(
            "B",
            Category::Language,
            build_usage(
                1,
                (false, build_year_month(2022, Month::June)),
                build_year_month(2022, Month::June),
            ),
        );

        let result = rank_used_technologies(vec![&personal_only, &professional]);

        assert_eq!(get_names(&result), ["B", "A"]);
    }

    #[test]
    fn rank_used_technologies_orders_by_name_when_usage_is_equal() {
        let typescript = build_used("TypeScript", Category::Language, build_same_usage());
        let go = build_used("Go", Category::Language, build_same_usage());

        let result = rank_used_technologies(vec![&typescript, &go]);

        assert_eq!(get_names(&result), ["Go", "TypeScript"]);
    }

    #[test]
    fn to_stack_panel_row_returns_gauge_when_given_max_count() {
        let used = build_used("Go", Category::Language, build_same_usage());
        let max_count = 2;

        let result = to_stack_panel_row(&used, max_count);

        assert_eq!(result.name, "Go");
        assert_eq!(result.count, 1);
        assert_eq!(result.gauge, 4);
    }

    #[test]
    fn to_gauge_returns_full_gauge_when_count_is_max() {
        let count = 3;
        let max_count = 3;

        let result = to_gauge(count, max_count);

        assert_eq!(result, GAUGE_SIZE);
    }

    #[test]
    fn to_gauge_rounds_up_when_count_is_below_max() {
        let count = 1;
        let max_count = 3;

        let result = to_gauge(count, max_count);

        assert_eq!(result, 3);
    }
}
