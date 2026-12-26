use laravel::db::{Condition, Json};
use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Post, User};

/// A message in a reader's inbox. Laravel Rust has no database notifications, so this model reads
/// and writes the rows that the PHP app's `database` channel uses.
#[model]
pub struct Notification {
    pub id: Uuid,
    pub r#type: String,
    pub notifiable_type: String,
    pub notifiable_id: i64,
    pub data: Json<StoryPublished>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Notification {
    /// The class names that the PHP app stores.
    pub const STORY_PUBLISHED: &str = "App\\Notifications\\StoryPublished";
    pub const USER: &str = "App\\Models\\User";

    pub fn is_for(reader: &User) -> Condition {
        Notification::notifiable_type.eq(Self::USER) & Notification::notifiable_id.eq(reader.id)
    }

    pub fn is_unread() -> Condition {
        Notification::read_at.is_null()
    }
}

/// The public details of a new story. Only pen names are stored, never private account details.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryPublished {
    pub post_id: i64,
    pub title: String,
    pub excerpt: Option<String>,
    pub slug: String,
    pub author: PenName,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PenName {
    pub name: String,
    pub username: String,
}

impl From<&User> for PenName {
    fn from(user: &User) -> Self {
        Self {
            name: user.name.clone(),
            username: user.username.clone(),
        }
    }
}

impl StoryPublished {
    pub fn new(post: &Post, author: &User) -> Self {
        Self {
            post_id: post.id,
            title: post.title.clone(),
            excerpt: post.excerpt.clone(),
            slug: post.slug.clone(),
            author: author.into(),
        }
    }
}
