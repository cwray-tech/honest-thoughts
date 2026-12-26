use laravel::queue::{Queueable, job};

use crate::actions::notifications;
use crate::models::Post;

/// Notifies every follower who asked to hear when this author publishes.
#[derive(Queueable)]
pub struct NotifyFollowersOfNewStory {
    pub post: Post,
}

#[job]
impl NotifyFollowersOfNewStory {
    async fn handle(self) -> laravel::Result<()> {
        notifications::announce_to_followers(&self.post).await
    }
}
