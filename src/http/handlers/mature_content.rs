use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::query]
pub struct ReturnQuery {
    return_to: Option<String>,
}

/// Asks the reader to confirm they are an adult and want to see mature stories.
pub async fn show(Authenticated(reader): Authenticated<User>, Query(query): Query<ReturnQuery>) -> Page {
    inertia::render(
        "MatureContent",
        props! {
            returnTo => query.return_to.filter(|path| is_path_on_this_site(path)),
            confirmed => reader.can_view_mature_content(),
        },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmMatureContent {
    #[validate(accepted)]
    #[allow(dead_code, reason = "the rule above checks it")]
    confirm: bool,
    #[validate(max_length(2000))]
    return_to: Option<String>,
}

/// Records the reader's confirmation and takes them back to the story.
pub async fn store(
    Authenticated(mut reader): Authenticated<User>,
    Valid(input): Valid<ConfirmMatureContent>,
) -> laravel::Result<Redirect> {
    update!(reader {
        mature_content_confirmed_at: laravel::now()
    })
    .await?;

    let destination = input
        .return_to
        .filter(|path| is_path_on_this_site(path))
        .unwrap_or_else(|| "/".to_owned());

    Ok(Redirect::to(destination))
}

/// Browsers read `//evil.test` and `/\evil.test` as another site, and drop tabs and line breaks
/// before they look.
fn is_path_on_this_site(path: &str) -> bool {
    path.starts_with('/') && !path.starts_with("//") && !path.contains(|c: char| c == '\\' || c.is_control())
}
