use laravel::model::create;

use crate::models::{Comment, Post, User};

/// Adds a comment to a story. Replies always join the thread of the top-level comment.
pub async fn add(author: &User, post: &Post, body: &str, reply_to: Option<&Comment>) -> laravel::Result<Comment> {
    create!(Comment {
        author: author,
        post: post,
        parent_id: reply_to.map(|comment| comment.parent_id.unwrap_or(comment.id)),
        body: body.trim(),
    })
    .await
}
