use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comments", |table| {
            table.id();
            table.text("body");
            table.timestamp("hidden_at").nullable();
            table.string("hidden_reason").nullable();
            table.timestamps();
            table.soft_deletes();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("comments")
                .cascade_on_delete();

            table.index(["post_id", "parent_id", "created_at"]);
        })
        .await
}
