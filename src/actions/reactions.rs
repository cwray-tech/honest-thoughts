use laravel::model::create;

use crate::models::{Post, Reaction, ReactionType, User};

/// Sets the reader's single reaction to a story. Choosing their current reaction again removes it.
pub async fn react(reader: &User, post: &Post, chosen: ReactionType) -> laravel::Result<()> {
    let existing = Reaction::query()
        .filter(Reaction::post_id.eq(post.id) & Reaction::user_id.eq(reader.id))
        .first()
        .await?;

    if let Some(reaction) = existing
        && reaction.r#type == chosen
    {
        reaction.delete().await?;

        return Ok(());
    }

    Reaction::update_or_create(
        Reaction::post_id.eq(post.id) & Reaction::user_id.eq(reader.id),
        create!(Reaction { r#type: chosen, .. }),
    )
    .await?;

    Ok(())
}
