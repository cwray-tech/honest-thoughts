use laravel::db::Condition;
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::http::resources::PostSummaryResource;
use crate::models::{Post, User};

/// The latest published stories the reader is allowed to see, or the landing page for guests.
pub async fn index(request: Request) -> laravel::Result<Page> {
    let Some(reader): Option<User> = request.user().await? else {
        return Ok(inertia::render("Landing", props! {}));
    };

    Ok(inertia::render(
        "Feed",
        props! {
            posts => inertia::scroll_with(async move || {
                page_of_stories(Post::visible_to(Some(&reader)), PostSummaryResource::listed).await
            }),
        },
    ))
}

/// A page of the matching stories, newest first.
pub async fn page_of_stories(
    stories: Condition,
    to_resource: fn(&Post) -> PostSummaryResource,
) -> laravel::Result<Paginator<PostSummaryResource>> {
    let posts = Post::query()
        .filter(stories)
        .with(Post::author)
        .with_count((Post::comments, Post::reactions))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(12)
        .await?;

    Ok(posts.map(|post| to_resource(&post)))
}
