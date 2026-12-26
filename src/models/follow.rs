use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::User;

/// A reader following an author. Follows are private: only the reader sees them.
#[model]
pub struct Follow {
    pub id: i64,
    pub follower_id: i64,
    pub author_id: i64,
    /// Whether the reader wants to hear when the author publishes.
    #[default]
    pub notify: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub follower: BelongsTo<User>,
    #[belongs_to]
    pub author: BelongsTo<User>,
}

/// What the follow button shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct FollowState {
    pub following: bool,
    pub notify: bool,
}

impl FollowState {
    /// Whether the viewer follows the author. There is nothing to show guests or the author.
    pub async fn between(viewer_id: Option<i64>, author_id: i64) -> laravel::Result<Option<Self>> {
        let Some(viewer_id) = viewer_id.filter(|id| *id != author_id) else {
            return Ok(None);
        };
        let follow = Follow::query()
            .filter(Follow::follower_id.eq(viewer_id) & Follow::author_id.eq(author_id))
            .first()
            .await?;

        Ok(Some(follow.as_ref().map(Self::from).unwrap_or_default()))
    }
}

impl From<&Follow> for FollowState {
    fn from(follow: &Follow) -> Self {
        Self {
            following: true,
            notify: follow.notify,
        }
    }
}
