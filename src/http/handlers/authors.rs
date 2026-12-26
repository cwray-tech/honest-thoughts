use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::feed::page_of_stories;
use crate::http::resources::{AuthorResource, PostSummaryResource};
use crate::models::{Follow, FollowState, Post, User};

/// An author's public profile and stories.
pub async fn show(author: User, request: Request) -> laravel::Result<Page> {
    let viewer: Option<User> = request.user().await?;
    let viewer_id = viewer.as_ref().map(|viewer| viewer.id);
    let author_id = author.id;
    let bio = author.bio.as_deref().unwrap_or_default().squish().limit(200);
    let description = if bio.is_empty() {
        format!("Stories by {} on {}.", author.name, laravel::config().app.name)
    } else {
        bio
    };

    Ok(inertia::render(
        "authors/Show",
        props! {
            author => AuthorResource::from(&author),
            followersCount => inertia::lazy(async move || {
                Follow::query().filter(Follow::author_id.eq(author_id)).count().await
            }),
            follow => inertia::lazy(async move || FollowState::between(viewer_id, author_id).await),
            posts => inertia::scroll_with(async move || {
                let stories = Post::visible_to(viewer.as_ref()) & Post::user_id.eq(author_id);

                page_of_stories(stories, PostSummaryResource::on_profile).await
            }),
        },
    )
    .with_view_data(
        "open_graph",
        json!({ "type": "profile", "title": author.name, "description": description }),
    ))
}
