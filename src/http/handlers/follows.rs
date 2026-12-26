use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::follows;
use crate::http::handlers::feed::page_of_stories;
use crate::http::resources::{FollowedAuthorResource, PostSummaryResource};
use crate::models::{Follow, Post, User};

#[laravel::query]
pub struct FollowingFilters {
    tab: Option<String>,
}

/// The latest stories from followed authors, and the authors themselves.
pub async fn index(
    Authenticated(reader): Authenticated<User>,
    Query(filters): Query<FollowingFilters>,
) -> laravel::Result<Page> {
    let reader_id = reader.id;
    let tab = match filters.tab.as_deref() {
        Some("authors") => "authors",
        _ => "stories",
    };

    Ok(inertia::render(
        "Following",
        props! {
            tab,
            stories => inertia::scroll_with(async move || {
                let is_followed = Post::author
                    .exists_where(User::followers.exists_where(Follow::follower_id.eq(reader_id)));

                page_of_stories(Post::visible_to(Some(&reader)) & is_followed, PostSummaryResource::listed).await
            }),
            authors => inertia::lazy(async move || {
                let follows = Follow::query()
                    .filter(Follow::follower_id.eq(reader_id))
                    .with(Follow::author)
                    .order_by(Follow::created_at.desc())
                    .order_by(Follow::id.desc())
                    .get()
                    .await?;

                Ok::<_, laravel::Error>(follows.iter().map(FollowedAuthorResource::from).collect::<Vec<_>>())
            }),
        },
    ))
}

pub async fn store(Authenticated(reader): Authenticated<User>, author: User) -> laravel::Result<Redirect> {
    follows::follow(&reader, &author).await?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(reader): Authenticated<User>, author: User) -> laravel::Result<Redirect> {
    follows::unfollow(&reader, &author).await?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateNotifications {
    notify: bool,
}

/// Turns hearing about an author's new stories on or off.
pub async fn update_notifications(
    Authenticated(reader): Authenticated<User>,
    author: User,
    Valid(input): Valid<UpdateNotifications>,
) -> laravel::Result<Redirect> {
    follows::set_notifications(&reader, &author, input.notify).await?;

    Ok(Redirect::back())
}
