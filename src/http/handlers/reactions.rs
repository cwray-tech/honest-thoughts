use laravel::prelude::*;

use crate::actions::reactions;
use crate::models::{Post, ReactionType, User};
use crate::policies::PostPolicy;

#[laravel::input]
#[validate(authorize(PostPolicy::react, route("post")))]
pub struct React {
    #[validate(required)]
    r#type: ReactionType,
}

/// Sets, switches, or clears the reader's reaction to a story.
pub async fn update(
    Authenticated(reader): Authenticated<User>,
    post: Post,
    Valid(input): Valid<React>,
) -> laravel::Result<Redirect> {
    reactions::react(&reader, &post, input.r#type).await?;

    Ok(Redirect::back())
}
