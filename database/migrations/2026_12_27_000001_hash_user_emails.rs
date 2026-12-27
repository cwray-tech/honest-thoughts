use laravel::db::{self, Transaction};

use crate::services::email_hash;

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for user in db::query!("SELECT id, email FROM users").select().await? {
        let id: i64 = user.try_get("id")?;
        let email: String = user.try_get("email")?;
        let email_hash = email_hash::make(&email).await?;

        db::query!("UPDATE users SET email_hash = {email_hash} WHERE id = {id}")
            .update()
            .await?;
    }

    Ok(())
}
