use laravel::http::{IntoResponse, Response};

use crate::actions::share_images;
use crate::models::{Post, User};

/// A story's link preview image. Only stories anyone may read get one, so mature or unpublished
/// stories never leak their text.
pub async fn show(_author: User, post: Post) -> laravel::Result<Response> {
    laravel::abort_if(!post.is_readable_by(None), 404)?;

    Ok(png(share_images::for_story(&post).await?))
}

pub async fn site() -> laravel::Result<Response> {
    Ok(png(share_images::for_site().await?))
}

fn png(image: Vec<u8>) -> Response {
    image
        .with_header("content-type", "image/png")
        .with_header("cache-control", "public, max-age=86400")
        .into_response()
}
