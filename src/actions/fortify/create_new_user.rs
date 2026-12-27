use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};
use laravel_fortify::contracts::CreatesNewUsers;

use crate::models::User;
use crate::services::email_hash::{self, UnusedEmail};

#[laravel::input]
#[validate(anyone, rules = Self::rules)]
struct NewUser {
    #[validate(required, max_length(60))]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required,
        min_length(3),
        max_length(30),
        regex(r"\A[a-z0-9_]+\z").message("Usernames may only contain lowercase letters, numbers and underscores."),
        unique(User::username)
    )]
    username: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

impl NewUser {
    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("email", [Rule::custom(UnusedEmail::default())]))
    }
}

/// Validates and creates a newly registered user.
pub struct CreateNewUser;

impl CreatesNewUsers<User> for CreateNewUser {
    async fn create(&self, request: &Request) -> laravel::Result<User> {
        let input: NewUser = request.validate().await?;

        create!(User {
            name: &input.name,
            username: &input.username,
            email_hash: email_hash::make(&input.email).await?,
            password: &input.password,
        })
        .await
    }
}
