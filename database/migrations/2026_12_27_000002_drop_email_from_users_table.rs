use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.drop_unique(["email"]);
        })
        .await?;

    // MySQL can drop a column without rewriting the rows, which would leave the addresses on disk...
    db::query!("UPDATE users SET email = ''").update().await?;

    tx.schema()
        .alter("users", |table| {
            table.drop_column("email");
        })
        .await
}
