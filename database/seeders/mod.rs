use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;
use crate::services::email_hash;

mod starter_content;

pub use starter_content::starter_content;

/// A moderator and a writer whose password is "password", and the starter stories.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory().admin() {
        name: "The Moderator",
        username: "moderator",
        email_hash: email_hash::make("admin@example.com").await?,
    })
    .await?;

    create!(User::factory() {
        name: "Quiet Fox",
        username: "quietfox",
        email_hash: email_hash::make("test@example.com").await?,
    })
    .await?;

    starter_content().await
}
