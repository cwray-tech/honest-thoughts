use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel_fortify::{PasskeyAuthenticatable, TwoFactorAuthenticatable};

use crate::models::{Follow, Post};

/// Accounts never keep an email address, only a hash that can recognize it when it is typed again.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    #[auth(username)]
    pub username: String,
    pub bio: Option<String>,
    #[auth(email)]
    #[serde(skip)]
    pub email_hash: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_admin: bool,
    pub mature_content_confirmed_at: Option<Timestamp>,
    #[serde(skip)]
    pub two_factor_secret: Option<String>,
    #[serde(skip)]
    pub two_factor_recovery_codes: Option<String>,
    pub two_factor_confirmed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    /// The stories that aren't deleted. Routes such as `/@{user}/{post}` bind through this
    /// relationship, so deleted stories respond with a 404.
    #[has_many(filter = Post::is_not_deleted())]
    pub posts: HasMany<Post>,
    #[has_many(foreign_key = "author_id")]
    pub followers: HasMany<Follow>,
}

impl User {
    pub fn can_view_mature_content(&self) -> bool {
        self.mature_content_confirmed_at.is_some()
    }
}

impl TwoFactorAuthenticatable for User {}

impl PasskeyAuthenticatable for User {
    fn passkey_username(&self) -> String {
        self.username.clone()
    }
}

/// Fortify requires this, but there is no address to give: mail sent to a user fails.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new("").with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        let username = format!("user_{}", fake.unique().number(1..=999_999_999));

        create!(User {
            name: fake.name(),
            username: username,
            email_hash: laravel::str::random(64),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.is_admin(true))
    }

    pub fn viewing_mature_content(self) -> Self {
        self.state(|user, _| user.mature_content_confirmed_at(laravel::now()))
    }
}
