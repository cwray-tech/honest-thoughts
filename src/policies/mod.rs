use laravel::auth::{Access, policy};

use crate::models::{Comment, Post, PostStatus, User};

pub struct PostPolicy;

pub struct CommentPolicy;

/// Every ability answers "not found" for a deleted story: routes that bind `{post}` by its id
/// also find deleted rows, because Laravel Rust has no soft deletes.
#[policy]
impl PostPolicy {
    /// Whether the user can open the story. Mature stories are gated separately.
    pub fn view(user: Option<&User>, post: &Post) -> bool {
        post.deleted_at.is_none() && (post.is_published() || post.is_owned_by(user))
    }

    pub fn update(user: &User, post: &Post) -> Access {
        allow_if(post, post.is_owned_by(Some(user)))
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        allow_if(post, post.is_owned_by(Some(user)))
    }

    /// Hidden stories stay hidden until a moderator acts.
    pub fn publish(user: &User, post: &Post) -> Access {
        allow_if(post, post.is_owned_by(Some(user)) && post.status != PostStatus::Hidden)
    }

    pub fn unpublish(user: &User, post: &Post) -> Access {
        allow_if(post, post.is_owned_by(Some(user)) && post.is_published())
    }

    pub fn report(user: &User, post: &Post) -> Access {
        allow_if(post, post.is_published() && !post.is_owned_by(Some(user)))
    }

    pub fn react(user: &User, post: &Post) -> Access {
        allow_if(post, is_open_to(user, post))
    }

    /// Whether the story remembers which page the user has open.
    pub fn keep_place(user: &User, post: &Post) -> Access {
        allow_if(post, is_open_to(user, post))
    }

    pub fn comment(user: &User, post: &Post) -> Access {
        allow_if(post, is_open_to(user, post) && post.comments_enabled)
    }
}

#[policy]
impl CommentPolicy {
    pub fn delete(user: &User, comment: &Comment) -> Access {
        allow_unless_deleted(comment.deleted_at.is_some(), comment.user_id == user.id)
    }

    pub async fn report(user: &User, comment: &Comment) -> laravel::Result<Access> {
        let post = Post::find_or_fail(comment.post_id).await?;
        let is_deleted = comment.deleted_at.is_some() || post.deleted_at.is_some();

        Ok(allow_unless_deleted(
            is_deleted,
            Self::allows_reporting(user, comment, &post),
        ))
    }
}

impl CommentPolicy {
    /// The rule behind `report`, for pages that already loaded the comment's story.
    pub fn allows_reporting(user: &User, comment: &Comment, post: &Post) -> bool {
        comment.user_id != user.id && !comment.is_removed() && is_open_to(user, post)
    }
}

/// Readers interact with published stories that they are allowed to read.
fn is_open_to(user: &User, post: &Post) -> bool {
    post.is_published() && post.is_readable_by(Some(user))
}

fn allow_if(post: &Post, is_allowed: bool) -> Access {
    allow_unless_deleted(post.deleted_at.is_some(), is_allowed)
}

fn allow_unless_deleted(is_deleted: bool, is_allowed: bool) -> Access {
    if is_deleted {
        Access::deny_as_not_found()
    } else if is_allowed {
        Access::allow()
    } else {
        Access::deny("This action is unauthorized.")
    }
}
