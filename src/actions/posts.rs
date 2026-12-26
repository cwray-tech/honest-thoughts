use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::validation::InvalidInput;
use serde_json::Value;

use crate::actions::stories;
use crate::jobs::NotifyFollowersOfNewStory;
use crate::models::{Post, PostStatus, User};
use crate::services::moderation::ContentModerator;

/// Builds a URL slug from the title with a random suffix, so titles never collide.
pub fn generate_slug(title: &str) -> String {
    let base: String = title.ascii().slug().chars().take(60).collect();
    let base = match base.trim_matches('-') {
        "" => "untitled",
        base => base,
    };

    format!("{base}-{}", str::random(8).to_lowercase())
}

pub async fn create_draft(author: &User) -> laravel::Result<Post> {
    create!(Post {
        author: author,
        slug: generate_slug(""),
        status: PostStatus::Draft,
    })
    .await
}

/// The parts of a story that the author changed. `None` leaves a part as it is.
#[derive(Default)]
pub struct Changes {
    pub title: Option<String>,
    pub body: Option<Option<Value>>,
    pub is_mature: Option<bool>,
}

pub async fn save_changes(post: &mut Post, changes: Changes) -> laravel::Result<()> {
    let title = changes
        .title
        .map_or_else(|| post.title.clone(), |title| title.trim().to_owned());
    let is_mature = changes.is_mature.unwrap_or(post.is_mature);

    // A story that was ever published keeps its address...
    let slug = if post.published_at.is_none() && title != post.title {
        generate_slug(&title)
    } else {
        post.slug.clone()
    };

    if let Some(body) = changes.body {
        let rendered = stories::render(body.as_ref());

        return update!(post {
            title: title,
            slug: slug,
            is_mature: is_mature,
            body: body,
            body_html: rendered.html,
            excerpt: rendered.excerpt,
            reading_time_minutes: rendered.reading_time_minutes,
        })
        .await;
    }

    update!(post {
        title: title,
        slug: slug,
        is_mature: is_mature
    })
    .await
}

pub struct PublishOptions {
    pub is_mature: bool,
    pub comments_enabled: bool,
    /// Replaces the title on the story's link preview image.
    pub share_quote: Option<String>,
}

/// Publishes a story, applying the author's mature label and the moderator's verdict.
///
/// Followers hear about a story once, when it first goes live.
pub async fn publish(
    post: &mut Post,
    options: PublishOptions,
    moderator: &dyn ContentModerator,
) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();

    if post.title.is_empty() {
        errors.add("title", "Give your story a title before publishing.");
    } else if post.excerpt.as_deref().is_none_or(|excerpt| excerpt.trim().is_empty()) {
        errors.add("body", "Write something before publishing.");
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let verdict = moderator.moderate(post).await?;
    let is_first_publish = post.published_at.is_none();
    let published_at = post.published_at.unwrap_or_else(|| laravel::now().timestamp());
    let is_mature = options.is_mature || verdict.is_mature;

    if let Some(reason) = verdict.held_because {
        return update!(post {
            is_mature: is_mature,
            comments_enabled: options.comments_enabled,
            share_quote: options.share_quote,
            published_at: published_at,
            status: PostStatus::Hidden,
            hidden_at: laravel::now(),
            hidden_reason: reason,
        })
        .await;
    }

    update!(post {
        is_mature: is_mature,
        comments_enabled: options.comments_enabled,
        share_quote: options.share_quote,
        published_at: published_at,
        status: PostStatus::Published,
    })
    .await?;

    if is_first_publish {
        NotifyFollowersOfNewStory { post: post.clone() }.dispatch().await?;
    }

    Ok(())
}

pub async fn unpublish(post: &mut Post) -> laravel::Result<()> {
    update!(post {
        status: PostStatus::Draft
    })
    .await
}
