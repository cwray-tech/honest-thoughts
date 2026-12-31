use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;
use crate::providers::PASSWORD_RULES;

#[laravel::query]
pub struct ResetLink {
    #[default]
    username: String,
}

pub async fn create(Params(token): Params<String>, Query(ResetLink { username }): Query<ResetLink>) -> Page {
    inertia::render(
        "auth/ResetPassword",
        props! { token, username, passwordRules => PASSWORD_RULES },
    )
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[validate(required)]
    username: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn store(passwords: Passwords<User>, Valid(input): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    let Some(user) = User::query().filter(User::username.eq(&input.username)).first().await? else {
        invalid!(email => "This password reset token is invalid.");
    };

    passwords.reset(&user.email_hash, &input.token, &input.password).await?;

    Ok(Redirect::to("/login").with("status", "Your password has been reset."))
}
