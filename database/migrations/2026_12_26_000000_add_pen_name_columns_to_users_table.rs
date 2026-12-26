use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("username").default("");
            table.text("bio").nullable();
            table.boolean("is_admin").default(false);
            table.timestamp("mature_content_confirmed_at").nullable();
            table.unique(["username"]);
        })
        .await
}
