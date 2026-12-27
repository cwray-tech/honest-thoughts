use laravel::db::{self, Transaction};

use crate::services::email_hash;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for user in db::query!("SELECT id, email FROM users").select().await? {
        let id: i64 = user.try_get("id")?;
        let email: String = user.try_get("email")?;
        let email_hash = email_hash::make(&email).await?;

        db::query!("UPDATE users SET email_hash = {email_hash} WHERE id = {id}")
            .update()
            .await?;
    }

    // Here rather than in a migration of its own, so that running this again after someone signs up on
    // the old version halfway hashes their address too...
    tx.schema()
        .alter("users", |table| {
            table.string("email_hash").length(64).change();
            table.unique(["email_hash"]);
        })
        .await
}
