use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Post, User};

/// The page a reader last had open in a story with several pages. Places are private: only the
/// reader sees them, never the author.
#[model]
pub struct ReadingPlace {
    pub id: i64,
    pub user_id: i64,
    pub post_id: i64,
    /// May be past the end if the author has shortened the story since.
    pub page: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub post: BelongsTo<Post>,
}
