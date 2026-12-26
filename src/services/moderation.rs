use async_trait::async_trait;

use crate::models::Post;

/// What a moderator decided about a story that is about to be published.
#[derive(Clone, Debug, Default)]
pub struct Verdict {
    pub is_mature: bool,
    /// Why the story must be hidden until a person reviews it.
    pub held_because: Option<String>,
}

#[async_trait]
pub trait ContentModerator: Send + Sync {
    async fn moderate(&self, post: &Post) -> laravel::Result<Verdict>;
}

/// Approves every story as its author labelled it.
pub struct NullModerator;

#[async_trait]
impl ContentModerator for NullModerator {
    async fn moderate(&self, _post: &Post) -> laravel::Result<Verdict> {
        Ok(Verdict::default())
    }
}
