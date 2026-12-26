use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::actions::comments;
use crate::models::{Comment, Post, User};
use crate::policies::{CommentPolicy, PostPolicy};

#[laravel::input]
#[validate(authorize(PostPolicy::comment, route("post")))]
pub struct StoreComment {
    #[validate(required.message("Write something before posting."), max_length(2000))]
    body: String,
    reply_to: Option<i64>,
}

/// Posts a comment or a reply.
pub async fn store(
    Authenticated(author): Authenticated<User>,
    post: Post,
    Valid(input): Valid<StoreComment>,
) -> laravel::Result<Redirect> {
    let reply_to = match input.reply_to {
        Some(id) => Some(find_visible_comment(&post, id).await?),
        None => None,
    };
    comments::add(&author, &post, &input.body, reply_to.as_ref()).await?;

    Ok(Redirect::back())
}

async fn find_visible_comment(post: &Post, id: i64) -> laravel::Result<Comment> {
    let comment = Comment::query()
        .filter(Comment::id.eq(id) & Comment::post_id.eq(post.id) & Comment::is_visible())
        .first()
        .await?;

    comment.ok_or_else(|| {
        let mut errors = InvalidInput::new();
        errors.add("reply_to", "That comment is no longer available.");

        errors.into()
    })
}

/// Deletes the reader's own comment. Its replies stay visible under a "[deleted]" placeholder.
pub async fn destroy(user: Authenticated<User>, mut comment: Comment) -> laravel::Result<Redirect> {
    user.authorize(CommentPolicy::delete, &comment).await?;

    comment.soft_delete().await?;
    inertia::flash("toast", json!({ "type": "success", "message": "Comment deleted." }))?;

    Ok(Redirect::back())
}
