use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reading_places", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.integer("page");
            table.timestamps();

            table.unique(["user_id", "post_id"]);
            table.index(["user_id", "updated_at"]);
        })
        .await
}
