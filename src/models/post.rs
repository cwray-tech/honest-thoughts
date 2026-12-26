use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{Comment, Reaction, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Published,
    Hidden,
}

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub share_quote: Option<String>,
    pub body: Option<Value>,
    pub body_html: Option<String>,
    #[default]
    pub reading_time_minutes: u16,
    #[default]
    pub is_mature: bool,
    #[default]
    pub comments_enabled: bool,
    #[default]
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    pub hidden_at: Option<Timestamp>,
    pub hidden_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    /// The comments that readers can see: neither deleted nor hidden.
    #[has_many(filter = Comment::is_visible())]
    pub comments: HasMany<Comment>,
    #[has_many]
    pub reactions: HasMany<Reaction>,
}

impl Post {
    /// Laravel Rust has no soft deletes: every query for stories must add this condition itself.
    pub fn is_not_deleted() -> Condition {
        Post::deleted_at.is_null()
    }

    /// The published stories the viewer may see in lists.
    pub fn visible_to(viewer: Option<&User>) -> Condition {
        let published =
            Post::is_not_deleted() & Post::status.eq(PostStatus::Published) & Post::published_at.is_not_null();

        if viewer.is_some_and(User::can_view_mature_content) {
            published
        } else {
            published & Post::is_mature.eq(false)
        }
    }

    pub fn is_published(&self) -> bool {
        self.status == PostStatus::Published
    }

    pub fn is_owned_by(&self, user: Option<&User>) -> bool {
        user.is_some_and(|user| user.id == self.user_id)
    }

    pub fn is_readable_by(&self, viewer: Option<&User>) -> bool {
        self.is_owned_by(viewer)
            || (self.is_published() && (!self.is_mature || viewer.is_some_and(User::can_view_mature_content)))
    }

    /// Marks the story as deleted and keeps its row, unlike `delete`, which removes it.
    pub async fn soft_delete(&mut self) -> laravel::Result<()> {
        update!(self {
            deleted_at: laravel::now()
        })
        .await
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        let slug = format!("story-{}", fake.unique().number(1..=999_999_999));

        create!(Post {
            author: User::factory(),
            title: fake.sentence(),
            excerpt: fake.sentence(),
            slug: slug,
            status: PostStatus::Published,
            published_at: laravel::now(),
        })
    }

    pub fn draft(self) -> Self {
        self.state(|post, _| post.status(PostStatus::Draft).published_at(None::<Timestamp>))
    }

    pub fn blank(self) -> Self {
        self.draft().state(|post, _| post.title("").excerpt(None::<String>))
    }

    pub fn hidden(self) -> Self {
        self.state(|post, _| {
            post.status(PostStatus::Hidden)
                .hidden_at(laravel::now())
                .hidden_reason("Illegal content")
        })
    }

    pub fn mature(self) -> Self {
        self.state(|post, _| post.is_mature(true))
    }
}
