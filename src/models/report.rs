use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Comment, Post, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportReason {
    Illegal,
    UnlabelledMature,
    Harassment,
    Spam,
    Other,
}

impl ReportReason {
    pub const ALL: [Self; 5] = [
        Self::Illegal,
        Self::UnlabelledMature,
        Self::Harassment,
        Self::Spam,
        Self::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Illegal => "Illegal content",
            Self::UnlabelledMature => "Mature content not labelled",
            Self::Harassment => "Harassment or doxxing",
            Self::Spam => "Spam",
            Self::Other => "Something else",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    #[default]
    Open,
    Actioned,
    Dismissed,
}

/// What a moderator decided to do about a report.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportResolution {
    Dismiss,
    HidePost,
    MarkMature,
    RemoveComment,
}

/// A reader's report about a story, or about one comment on it.
#[model]
pub struct Report {
    pub id: i64,
    pub post_id: i64,
    pub comment_id: Option<i64>,
    pub reporter_id: i64,
    pub reason: ReportReason,
    pub details: Option<String>,
    #[default]
    pub status: ReportStatus,
    pub resolved_by: Option<i64>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// The story, even when its author deleted it.
    #[belongs_to]
    pub post: BelongsTo<Post>,
    /// The comment, even when it was deleted. Reports about the story itself have none.
    #[belongs_to]
    pub comment: BelongsTo<Option<Comment>>,
    #[belongs_to]
    pub reporter: BelongsTo<User>,
}

impl Report {
    pub fn is_open() -> Condition {
        Report::status.eq(ReportStatus::Open)
    }
}

#[factory(Report)]
pub struct ReportFactory;

impl ReportFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Report> {
        create!(Report {
            post: Post::factory(),
            reporter: User::factory(),
            reason: ReportReason::Spam,
        })
    }
}
