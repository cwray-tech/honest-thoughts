use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reports", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("comment_id").nullable().constrained().cascade_on_delete();
            table.foreign_id("reporter_id").references("users").cascade_on_delete();
            table.string("reason");
            table.text("details").nullable();
            table.string("status").default("open");
            table.foreign_id("resolved_by").nullable().references("users").null_on_delete();
            table.timestamp("resolved_at").nullable();
            table.timestamps();

            table.index(["post_id", "reporter_id"]);
            table.index("status");
        })
        .await
}
