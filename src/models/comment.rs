use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Comment {
    pub id: i64,
    pub post_id: i64,
    pub user_id: i64,
    pub parent_id: Option<i64>,
    pub body: String,
    pub hidden_at: Option<Timestamp>,
    pub hidden_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub post: BelongsTo<Post>,
    #[belongs_to(foreign_key = "user_id")]
    pub author: BelongsTo<User>,
    /// The replies that readers can see.
    #[has_many(foreign_key = "parent_id", filter = Comment::is_visible())]
    pub replies: HasMany<Comment>,
}

impl Comment {
    pub fn is_visible() -> Condition {
        Comment::deleted_at.is_null() & Comment::hidden_at.is_null()
    }

    /// A story's top-level comments. Deleted and hidden ones stay while they have visible replies.
    pub fn threads_of(post: &Post) -> Condition {
        Comment::post_id.eq(post.id)
            & Comment::parent_id.is_null()
            & (Comment::is_visible() | Comment::replies.exists())
    }

    pub fn is_removed(&self) -> bool {
        self.deleted_at.is_some() || self.hidden_at.is_some()
    }

    /// Marks the comment as deleted and keeps its row, unlike `delete`, which removes it.
    pub async fn soft_delete(&mut self) -> laravel::Result<()> {
        update!(self {
            deleted_at: laravel::now()
        })
        .await
    }
}

#[factory(Comment)]
pub struct CommentFactory;

impl CommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Comment> {
        create!(Comment {
            post: Post::factory(),
            author: User::factory(),
            body: fake.sentence(),
        })
    }
}
