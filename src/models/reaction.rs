use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Post, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReactionType {
    Love,
    Funny,
    Wow,
    Sad,
    Angry,
    Grateful,
}

impl ReactionType {
    pub const ALL: [(Self, &str, &str); 6] = [
        (Self::Love, "Love", "❤️"),
        (Self::Funny, "Funny", "😂"),
        (Self::Wow, "Wow", "😮"),
        (Self::Sad, "Sad", "😢"),
        (Self::Angry, "Angry", "😡"),
        (Self::Grateful, "Grateful", "🙏"),
    ];
}

#[model]
pub struct Reaction {
    pub id: i64,
    pub post_id: i64,
    pub user_id: i64,
    pub r#type: ReactionType,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
