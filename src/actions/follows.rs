use laravel::model::{create, update};
use laravel::validation::InvalidInput;

use crate::models::{Follow, User};

/// Follows an author. Following someone you already follow changes nothing.
pub async fn follow(follower: &User, author: &User) -> laravel::Result<Follow> {
    if follower.id == author.id {
        let mut errors = InvalidInput::new();
        errors.add("author", "You cannot follow yourself.");

        return Err(errors.into());
    }

    Follow::first_or_create(
        Follow::follower_id.eq(follower.id) & Follow::author_id.eq(author.id),
        create!(Follow { .. }),
    )
    .await
}

/// Stops following an author, which also stops hearing when they publish.
pub async fn unfollow(follower: &User, author: &User) -> laravel::Result<()> {
    Follow::query()
        .filter(Follow::follower_id.eq(follower.id) & Follow::author_id.eq(author.id))
        .delete()
        .await?;

    Ok(())
}

/// Chooses whether to hear when an author publishes. Either choice follows the author.
pub async fn set_notifications(follower: &User, author: &User, notify: bool) -> laravel::Result<()> {
    let mut follow = follow(follower, author).await?;

    update!(follow { notify: notify }).await
}
