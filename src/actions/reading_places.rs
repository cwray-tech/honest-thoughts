use laravel::model::create;

use crate::actions::story_pages::StoryPages;
use crate::models::{Post, ReadingPlace, User};

/// Remembers the page a reader has open. The first page is where everyone starts, so opening it
/// keeps the place the reader already had.
pub async fn keep(reader: &User, post: &Post, page: usize) -> laravel::Result<()> {
    let page = StoryPages::of(post).nearest_to(page);

    if page == 1 {
        return Ok(());
    }

    ReadingPlace::update_or_create(
        ReadingPlace::user_id.eq(reader.id) & ReadingPlace::post_id.eq(post.id),
        create!(ReadingPlace {
            page: u32::try_from(page).unwrap_or(u32::MAX),
            updated_at: laravel::now(),
            ..
        }),
    )
    .await?;

    Ok(())
}

pub async fn forget(reader: &User, post: &Post) -> laravel::Result<()> {
    ReadingPlace::query()
        .filter(ReadingPlace::user_id.eq(reader.id) & ReadingPlace::post_id.eq(post.id))
        .delete()
        .await?;

    Ok(())
}

/// The page the reader can continue from, if they got past the first one.
pub async fn page_to_continue(reader: &User, post: &Post) -> laravel::Result<Option<usize>> {
    let place = ReadingPlace::query()
        .filter(ReadingPlace::user_id.eq(reader.id) & ReadingPlace::post_id.eq(post.id))
        .first()
        .await?;
    let page = place.map(|place| StoryPages::of(post).nearest_to(place.page as usize));

    Ok(page.filter(|page| *page > 1))
}
