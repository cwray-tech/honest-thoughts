use laravel::http::Response;
use laravel::prelude::*;
use serde::Deserialize;

use crate::http::handlers::posts;
use crate::models::{Post, User};

#[derive(Deserialize)]
pub struct PageParams {
    page: usize,
}

/// One page of a long story. The first page lives at the story's own address.
pub async fn show(
    author: User,
    post: Post,
    Params(params): Params<PageParams>,
    request: Request,
) -> laravel::Result<Response> {
    laravel::abort_if(params.page <= 1, 404)?;

    posts::open_at(params.page, author, post, request).await
}
