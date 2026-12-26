use laravel::http::{Next, Request, Response, middleware};

use crate::models::User;

/// Only lets moderators through. Runs after `Authenticate`, which sends guests to the login page.
#[middleware]
pub async fn ensure_user_is_admin(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    laravel::abort_if(!user.is_some_and(|user| user.is_admin), 403)?;

    Ok(next.run(request).await)
}
