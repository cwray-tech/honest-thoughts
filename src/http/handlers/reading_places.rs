use laravel::http::NoContent;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::reading_places;
use crate::http::resources::ReadingPlaceResource;
use crate::models::{Post, ReadingPlace, User};
use crate::policies::PostPolicy;

/// The stories the reader is in the middle of, leaving out any they may no longer open.
pub async fn index(Authenticated(reader): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Reading",
        props! {
            places => inertia::scroll_with(async move || {
                let is_open = ReadingPlace::post.exists_where(Post::visible_to(Some(&reader)));
                let places = ReadingPlace::query()
                    .filter(ReadingPlace::user_id.eq(reader.id) & is_open)
                    .with(ReadingPlace::post.with(Post::author))
                    .order_by(ReadingPlace::updated_at.desc())
                    .order_by(ReadingPlace::id.desc())
                    .paginate(12)
                    .await?;

                Ok::<_, laravel::Error>(places.map(|place| ReadingPlaceResource::from(&place)))
            }),
        },
    ))
}

#[laravel::input]
#[validate(authorize(PostPolicy::keep_place, route("post")))]
pub struct KeepPlace {
    #[validate(min_value(1))]
    page: u32,
}

/// Saves the page the reader has open.
pub async fn update(
    Authenticated(reader): Authenticated<User>,
    post: Post,
    Valid(input): Valid<KeepPlace>,
) -> laravel::Result<NoContent> {
    reading_places::keep(&reader, &post, input.page as usize).await?;

    Ok(NoContent)
}

/// Forgets the reader's place, when they finish the story or take it off their list.
pub async fn destroy(Authenticated(reader): Authenticated<User>, post: Post) -> laravel::Result<NoContent> {
    reading_places::forget(&reader, &post).await?;

    Ok(NoContent)
}
