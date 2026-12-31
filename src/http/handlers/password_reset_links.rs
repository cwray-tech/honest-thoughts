use laravel::auth::{Passwords, ResetPasswordEmail};
use laravel::inertia::{self, Page, props};
use laravel::mail::{self, Address};
use laravel::prelude::*;

use crate::http::handlers::new_passwords;
use crate::models::User;
use crate::services::email_hash;

pub async fn create(request: Request) -> laravel::Result<Page> {
    let status: Option<String> = request.session()?.get("status");

    Ok(inertia::render("auth/ForgotPassword", props! { status }))
}

#[laravel::input]
#[validate(anyone)]
pub struct RequestResetLink {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

/// Emails a reset link to the address that was typed, since accounts don't keep theirs.
pub async fn store(passwords: Passwords<User>, Valid(input): Valid<RequestResetLink>) -> laravel::Result<Redirect> {
    let email_hash = email_hash::make(&input.email).await?;

    passwords
        .send_reset_link_with(&email_hash, async |user: User, token: String| {
            // The username, because hosts log the addresses of the pages people open...
            let url = route!(new_passwords::create, token = &token, username = &user.username)?.to_string();
            let recipient = Address::new(&input.email).with_name(&user.name);

            mail::to(recipient).queue(ResetPasswordEmail { url, token }).await
        })
        .await?;

    Ok(Redirect::back().with(
        "status",
        "If that address has an account, we've emailed it a reset link.",
    ))
}
