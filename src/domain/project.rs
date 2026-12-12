pub mod image_key;
pub mod period;
pub mod project_id;
pub mod project_kind;
pub mod publication;
pub mod work;
pub mod work_id;
pub mod year_month;

use std::collections::HashSet;

use period::Period;
use project_id::ProjectId;
use project_kind::{Personal, Professional, ProjectKind};
use publication::Publication;
use work::Work;

use crate::domain::technology::technology_id::TechnologyId;

/// 1 件の案件。種類 `K` は `Professional` か `Personal` のどちらか。
#[expect(dead_code, reason = "ページとクエリサービスから使うまでの間")]
pub struct Project<K: ProjectKind> {
    pub id: ProjectId,
    pub title: String,
    pub description: String,
    pub period: Period,
    pub tech_stack: HashSet<TechnologyId>,
    pub publication: Publication,
    pub kind: K,
}

/// 種類がまだ分からない案件。保存先から読んだ案件や、種類の混ざった一覧に使う。
pub enum AnyProject {
    Professional(Project<Professional>),
    Personal(Project<Personal>),
}

#[derive(Debug)]
#[expect(dead_code, reason = "ページとクエリサービスから使うまでの間")]
pub enum PublishError {
    RemovedUpstream,
}

#[derive(Debug)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "ページとクエリサービスから使うまでの間")
)]
pub enum DeleteError {
    NotRemovedUpstream,
}

/// 消してよいと確かめた案件。`Project::ensure_deletable` の外では作れない。
/// 保存を担う側の削除は、ID ではなくこれを受け取ることで、確かめずに消す呼び出しを書けなくする。
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "保存を担う側の削除から使うまでの間")
)]
pub struct Deletable {
    pub id: ProjectId,
    /// 中身が非公開なので、このモジュールの外では `Deletable` を作れない
    _checked: (),
}

#[derive(Debug)]
#[expect(dead_code, reason = "ページとクエリサービスから使うまでの間")]
pub enum AddWorkError {
    RemovedUpstream,
    AlreadyHasWork,
}

impl<K: ProjectKind> Project<K> {
    pub fn new(
        id: ProjectId,
        title: String,
        description: String,
        period: Period,
        tech_stack: HashSet<TechnologyId>,
        publication: Publication,
        kind: K,
    ) -> Self {
        Self {
            id,
            title,
            description,
            period,
            tech_stack,
            publication,
            kind,
        }
    }

    #[expect(dead_code, reason = "ページとクエリサービスから使うまでの間")]
    pub fn publish(self) -> Result<Self, PublishError> {
        if self.publication == Publication::RemovedUpstream {
            return Err(PublishError::RemovedUpstream);
        }
        Ok(Self {
            publication: Publication::Published,
            ..self
        })
    }

    #[expect(dead_code, reason = "ページとクエリサービスから使うまでの間")]
    pub fn unpublish(self) -> Self {
        let publication = match self.publication {
            Publication::Published => Publication::Unpublished,
            other => other,
        };
        Self {
            publication,
            ..self
        }
    }

    /// 別システムから消えた案件に印を付ける。案件と作品は消さずに残し、公開もしない。
    #[expect(dead_code, reason = "ページとクエリサービスから使うまでの間")]
    pub fn mark_removed_upstream(self) -> Self {
        Self {
            publication: Publication::RemovedUpstream,
            ..self
        }
    }

    /// このサイトから消してよいかを確かめる。消してよいのは、別システムから消えた案件だけ。
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "ページとクエリサービスから使うまでの間")
    )]
    pub fn ensure_deletable(&self) -> Result<Deletable, DeleteError> {
        if self.publication != Publication::RemovedUpstream {
            return Err(DeleteError::NotRemovedUpstream);
        }
        Ok(Deletable {
            id: self.id,
            _checked: (),
        })
    }
}

impl Project<Personal> {
    /// 作品を足す。公開していない個人開発にも足せる（公開するまで作品は見えない）。
    /// 別システムから消えた案件には足せない。実務の案件にはこのメソッドが無い。
    #[expect(dead_code, reason = "ページとクエリサービスから使うまでの間")]
    pub fn add_work(self, work: Work) -> Result<Self, AddWorkError> {
        if self.publication == Publication::RemovedUpstream {
            return Err(AddWorkError::RemovedUpstream);
        }
        if self.kind.work.is_some() {
            return Err(AddWorkError::AlreadyHasWork);
        }
        Ok(Self {
            kind: Personal { work: Some(work) },
            ..self
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::Month;
    use ulid::Ulid;

    use super::*;
    use crate::domain::project::year_month::YearMonth;

    fn professional_project(publication: Publication) -> Project<Professional> {
        let start = YearMonth {
            year: 2025,
            month: Month::March,
        };
        Project::new(
            ProjectId::from(Ulid::from(1)),
            String::new(),
            String::new(),
            Period::from_dates(start, None).unwrap(),
            HashSet::new(),
            publication,
            Professional,
        )
    }

    #[test]
    fn ensure_deletable_returns_deletable_when_removed_upstream() {
        let project = professional_project(Publication::RemovedUpstream);

        let result = project.ensure_deletable();

        let Ok(deletable) = result else {
            panic!("expected Ok, got an error");
        };
        assert_eq!(deletable.id, ProjectId::from(Ulid::from(1)));
    }

    #[test]
    fn ensure_deletable_fails_when_published() {
        let project = professional_project(Publication::Published);

        let result = project.ensure_deletable();

        assert!(matches!(result, Err(DeleteError::NotRemovedUpstream)));
    }
}
