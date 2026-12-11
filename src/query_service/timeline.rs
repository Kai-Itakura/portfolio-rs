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
    /// `2023.01 - 2023.06（6ヶ月）`、継続中は `2026.07 - 現在`
    pub period_label: String,
    pub is_ongoing: bool,
    pub technologies: Vec<String>,
}

/// DB から読んだ案件 1 件分。公開中の案件だけで、技術は名前に置き換え済み
struct TimelineRow {
    title: String,
    description: String,
    start: YearMonth,
    end: Option<YearMonth>,
    technologies: Vec<String>,
}

pub fn get_timeline(db: &InMemoryDb) -> Timeline {
    let rows = fetch_timeline_rows(db);
    to_timeline(rows)
}

// ---- I/O: DB から読む ----

/// 公開中の案件を読む。登録されていない技術の ID は飛ばす
fn fetch_timeline_rows(db: &InMemoryDb) -> Vec<TimelineRow> {
    let projects = db.projects.read().unwrap_or_else(PoisonError::into_inner);
    projects
        .values()
        .filter_map(|project| match project {
            AnyProject::Professional(project) => to_timeline_row(project, &db.technologies),
            AnyProject::Personal(project) => to_timeline_row(project, &db.technologies),
        })
        .collect()
}

fn to_timeline_row<K: ProjectKind>(
    project: &Project<K>,
    technologies: &HashMap<TechnologyId, Technology>,
) -> Option<TimelineRow> {
    if project.publication != Publication::Published {
        return None;
    }
    let (start, end) = match project.period {
        Period::Past { start, end } => (start, Some(end)),
        Period::Ongoing { start } => (start, None),
    };
    Some(TimelineRow {
        title: project.title.clone(),
        description: project.description.clone(),
        start,
        end,
        technologies: project
            .tech_stack
            .iter()
            .filter_map(|id| technologies.get(id))
            .map(|technology| technology.name.clone())
            .collect(),
    })
}

// ---- 計算: 読んだ値から表示用の値を作る ----

fn to_timeline(rows: Vec<TimelineRow>) -> Timeline {
    Timeline {
        items: sort_timeline_rows(rows)
            .into_iter()
            .map(to_timeline_item)
            .collect(),
    }
}

/// 開始が新しい順。開始が同じなら、継続中 → 終了が新しい順
fn sort_timeline_rows(mut rows: Vec<TimelineRow>) -> Vec<TimelineRow> {
    rows.sort_by(|a, b| {
        b.start
            .cmp(&a.start)
            .then_with(|| to_end_sort_key(b.end).cmp(&to_end_sort_key(a.end)))
    });
    rows
}

fn to_end_sort_key(end: Option<YearMonth>) -> (bool, Option<YearMonth>) {
    (end.is_none(), end)
}

fn to_timeline_item(row: TimelineRow) -> TimelineItem {
    TimelineItem {
        title: row.title,
        description: row.description,
        period_label: to_period_label(row.start, row.end),
        is_ongoing: row.end.is_none(),
        technologies: sort_names(row.technologies),
    }
}

/// 終わった案件は `2023.01 - 2023.06（6ヶ月）`、継続中は `2026.07 - 現在`
fn to_period_label(start: YearMonth, end: Option<YearMonth>) -> String {
    match end {
        Some(end) => format!(
            "{} - {}（{}）",
            to_year_month_label(start),
            to_year_month_label(end),
            to_length_label(to_length_in_months(start, end))
        ),
        None => format!("{} - 現在", to_year_month_label(start)),
    }
}

/// `2023.01`。月は 2 桁
fn to_year_month_label(year_month: YearMonth) -> String {
    format!(
        "{}.{:02}",
        year_month.year,
        year_month.month.number_from_month()
    )
}

/// 開始月と終了月を両方含めて数える
fn to_length_in_months(start: YearMonth, end: YearMonth) -> i32 {
    let months =
        |year_month: YearMonth| year_month.year * 12 + year_month.month.number_from_month() as i32;
    months(end) - months(start) + 1
}

/// 12 ヶ月以上は `1年4ヶ月`。ちょうど年で割り切れるときは `1年`
fn to_length_label(months: i32) -> String {
    let (years, rest) = (months / 12, months % 12);
    match (years, rest) {
        (0, _) => format!("{rest}ヶ月"),
        (_, 0) => format!("{years}年"),
        _ => format!("{years}年{rest}ヶ月"),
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

    fn build_row(
        n: u128,
        start: YearMonth,
        end: Option<YearMonth>,
        technologies: &[&str],
    ) -> TimelineRow {
        TimelineRow {
            title: format!("案件{n}"),
            description: String::new(),
            start,
            end,
            technologies: technologies.iter().map(|name| name.to_string()).collect(),
        }
    }

    fn get_item_titles(items: &[TimelineItem]) -> Vec<&str> {
        items.iter().map(|item| item.title.as_str()).collect()
    }

    fn get_row_titles(rows: &[TimelineRow]) -> Vec<&str> {
        rows.iter().map(|row| row.title.as_str()).collect()
    }

    #[test]
    fn get_timeline_returns_published_items_newest_first_when_db_has_projects() {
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
                    build_year_month(2025, Month::March),
                    None,
                    Publication::Published,
                ),
                build_professional(
                    3,
                    build_year_month(2026, Month::January),
                    None,
                    Publication::Unpublished,
                ),
            ],
            vec![],
        );

        let result = get_timeline(&db);

        assert_eq!(get_item_titles(&result.items), ["案件2", "案件1"]);
    }

    #[test]
    fn fetch_timeline_rows_returns_project_when_published() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2025, Month::March),
                Some(build_year_month(2025, Month::September)),
                Publication::Published,
            )],
            vec![],
        );

        let result = fetch_timeline_rows(&db);

        let [row] = result.as_slice() else {
            panic!("expected one row");
        };
        assert_eq!(row.title, "案件1");
        assert_eq!(row.description, "案件1の説明");
        assert_eq!(row.start, build_year_month(2025, Month::March));
        assert_eq!(row.end, Some(build_year_month(2025, Month::September)));
    }

    #[test]
    fn fetch_timeline_rows_excludes_project_when_unpublished() {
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

        let result = fetch_timeline_rows(&db);

        assert!(result.is_empty());
    }

    #[test]
    fn fetch_timeline_rows_returns_none_end_when_ongoing() {
        let db = build_db(
            vec![build_professional(
                1,
                build_year_month(2026, Month::January),
                None,
                Publication::Published,
            )],
            vec![],
        );

        let result = fetch_timeline_rows(&db);

        assert_eq!(result[0].end, None);
    }

    #[test]
    fn fetch_timeline_rows_includes_personal_project_when_published() {
        let personal = AnyProject::Personal(build_project(
            1,
            build_year_month(2026, Month::July),
            None,
            Publication::Published,
            &[],
            Personal { work: None },
        ));
        let db = build_db(vec![personal], vec![]);

        let result = fetch_timeline_rows(&db);

        assert_eq!(result.len(), 1);
    }

    #[test]
    fn fetch_timeline_rows_excludes_personal_project_when_unpublished() {
        let personal = AnyProject::Personal(build_project(
            1,
            build_year_month(2026, Month::July),
            None,
            Publication::Unpublished,
            &[],
            Personal { work: None },
        ));
        let db = build_db(vec![personal], vec![]);

        let result = fetch_timeline_rows(&db);

        assert!(result.is_empty());
    }

    #[test]
    fn fetch_timeline_rows_skips_technology_when_not_registered() {
        let with_stack = AnyProject::Professional(build_project(
            1,
            build_year_month(2025, Month::March),
            None,
            Publication::Published,
            &[10, 99],
            Professional,
        ));
        let db = build_db(vec![with_stack], vec![build_technology(10, "Go")]);

        let result = fetch_timeline_rows(&db);

        assert_eq!(result[0].technologies, ["Go"]);
    }

    #[test]
    fn to_timeline_item_marks_ongoing_when_end_is_none() {
        let row = build_row(1, build_year_month(2026, Month::July), None, &[]);

        let result = to_timeline_item(row);

        assert!(result.is_ongoing);
    }

    #[test]
    fn to_timeline_item_marks_not_ongoing_when_project_has_ended() {
        let row = build_row(
            1,
            build_year_month(2025, Month::March),
            Some(build_year_month(2025, Month::September)),
            &[],
        );

        let result = to_timeline_item(row);

        assert!(!result.is_ongoing);
    }

    #[test]
    fn to_timeline_item_sorts_technology_names_when_project_has_several() {
        let row = build_row(
            1,
            build_year_month(2025, Month::March),
            None,
            &["TypeScript", "Go", "React"],
        );

        let result = to_timeline_item(row);

        assert_eq!(result.technologies, ["Go", "React", "TypeScript"]);
    }

    #[test]
    fn to_period_label_returns_range_and_length_when_project_has_ended() {
        let start = build_year_month(2023, Month::January);
        let end = Some(build_year_month(2023, Month::June));

        let result = to_period_label(start, end);

        assert_eq!(result, "2023.01 - 2023.06（6ヶ月）");
    }

    #[test]
    fn to_period_label_returns_until_now_when_ongoing() {
        let start = build_year_month(2026, Month::July);
        let end = None;

        let result = to_period_label(start, end);

        assert_eq!(result, "2026.07 - 現在");
    }

    #[test]
    fn to_year_month_label_pads_month_to_two_digits_when_month_is_single_digit() {
        let year_month = build_year_month(2025, Month::March);

        let result = to_year_month_label(year_month);

        assert_eq!(result, "2025.03");
    }

    #[test]
    fn to_length_in_months_counts_both_end_months_when_period_is_within_a_year() {
        let start = build_year_month(2025, Month::March);
        let end = build_year_month(2025, Month::September);

        let result = to_length_in_months(start, end);

        assert_eq!(result, 7);
    }

    #[test]
    fn to_length_in_months_counts_months_across_years_when_period_spans_years() {
        let start = build_year_month(2023, Month::November);
        let end = build_year_month(2025, Month::February);

        let result = to_length_in_months(start, end);

        assert_eq!(result, 16);
    }

    #[test]
    fn to_length_in_months_returns_one_when_start_and_end_are_same_month() {
        let start = build_year_month(2023, Month::July);
        let end = build_year_month(2023, Month::July);

        let result = to_length_in_months(start, end);

        assert_eq!(result, 1);
    }

    #[test]
    fn to_length_label_returns_months_when_under_a_year() {
        let months = 6;

        let result = to_length_label(months);

        assert_eq!(result, "6ヶ月");
    }

    #[test]
    fn to_length_label_returns_years_only_when_divisible_by_twelve() {
        let months = 24;

        let result = to_length_label(months);

        assert_eq!(result, "2年");
    }

    #[test]
    fn to_length_label_returns_years_and_months_when_over_a_year() {
        let months = 16;

        let result = to_length_label(months);

        assert_eq!(result, "1年4ヶ月");
    }

    #[test]
    fn sort_names_returns_alphabetical_order_when_names_are_unordered() {
        let names = vec!["TypeScript".to_string(), "Go".to_string()];

        let result = sort_names(names);

        assert_eq!(result, ["Go", "TypeScript"]);
    }

    #[test]
    fn sort_timeline_rows_puts_newest_start_first_when_starts_differ() {
        let rows = vec![
            build_row(1, build_year_month(2023, Month::July), None, &[]),
            build_row(2, build_year_month(2025, Month::August), None, &[]),
            build_row(3, build_year_month(2025, Month::March), None, &[]),
        ];

        let result = sort_timeline_rows(rows);

        assert_eq!(get_row_titles(&result), ["案件2", "案件3", "案件1"]);
    }

    #[test]
    fn sort_timeline_rows_puts_ongoing_first_when_starts_are_equal() {
        let rows = vec![
            build_row(
                1,
                build_year_month(2025, Month::March),
                Some(build_year_month(2025, Month::September)),
                &[],
            ),
            build_row(2, build_year_month(2025, Month::March), None, &[]),
        ];

        let result = sort_timeline_rows(rows);

        assert_eq!(get_row_titles(&result), ["案件2", "案件1"]);
    }

    #[test]
    fn sort_timeline_rows_puts_later_end_first_when_starts_are_equal() {
        let rows = vec![
            build_row(
                1,
                build_year_month(2025, Month::March),
                Some(build_year_month(2025, Month::May)),
                &[],
            ),
            build_row(
                2,
                build_year_month(2025, Month::March),
                Some(build_year_month(2025, Month::September)),
                &[],
            ),
        ];

        let result = sort_timeline_rows(rows);

        assert_eq!(get_row_titles(&result), ["案件2", "案件1"]);
    }
}
