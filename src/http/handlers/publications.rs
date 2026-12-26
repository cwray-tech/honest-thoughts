use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::posts::{self, PublishOptions};
use crate::http::handlers::{posts as stories, write};
use crate::models::{Post, User};
use crate::policies::PostPolicy;
use crate::services::moderation::ContentModerator;

#[laravel::input]
#[validate(authorize(PostPolicy::publish, route("post")))]
pub struct PublishStory {
    is_mature: bool,
    comments_enabled: Option<bool>,
    #[validate(max_length(280))]
    share_quote: Option<String>,
}

pub async fn store(
    Authenticated(author): Authenticated<User>,
    mut post: Post,
    moderator: Inject<dyn ContentModerator>,
    Valid(input): Valid<PublishStory>,
) -> laravel::Result<Redirect> {
    let options = PublishOptions {
        is_mature: input.is_mature,
        comments_enabled: input.comments_enabled.unwrap_or(true),
        share_quote: input
            .share_quote
            .map(|quote| quote.squish())
            .filter(|quote| !quote.is_empty()),
    };
    posts::publish(&mut post, options, &*moderator).await?;

    if !post.is_published() {
        inertia::flash(
            "toast",
            json!({ "type": "info", "message": "Your story is being held for review." }),
        )?;

        return Ok(redirect!(write::index));
    }

    inertia::flash("toast", json!({ "type": "success", "message": "Your story is live." }))?;

    Ok(redirect!(stories::show, &author, &post))
}

/// Moves a story back to drafts.
pub async fn destroy(user: Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::unpublish, &post).await?;

    posts::unpublish(&mut post).await?;
    inertia::flash(
        "toast",
        json!({ "type": "success", "message": "Story moved back to drafts." }),
    )?;

    Ok(Redirect::back())
}
