use laravel::db::Transaction;

/// The PHP app kept the email address of everyone who asked for a reset link here. Reset tokens are
/// in the cache now.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().drop_if_exists("password_reset_tokens").await
}
