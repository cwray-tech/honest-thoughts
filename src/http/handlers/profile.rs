use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub async fn edit(request: Request) -> laravel::Result<Page> {
    let status: Option<String> = request.session()?.get("status");

    Ok(inertia::render("settings/Profile", props! { status }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(60))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required,
        min_length(3),
        max_length(30),
        regex(r"\A[a-z0-9_]+\z").message("Usernames may only contain lowercase letters, numbers and underscores."),
        unique(User::username, ignore = user)
    )]
    username: String,
    #[validate(max_length(500))]
    bio: Option<String>,
    // Fortify looks accounts up by their lowercase email address...
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    update!(user {
        name: input.name,
        username: input.username,
        bio: input.bio,
        email: input.email,
    })
    .await?;
    inertia::flash("toast", json!({ "type": "success", "message": "Profile updated." }))?;

    Ok(redirect!(self::edit))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    #[allow(dead_code, reason = "the rule above checks it")]
    password: Password,
}

/// Permanently deletes the account and, through the foreign keys, everything it owns.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    Valid(_): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    user.delete().await?;

    Ok(Redirect::to("/"))
}
