use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("title").default("");
            table.string("slug").unique();
            table.text("excerpt").nullable();
            table.string("share_quote").nullable();
            table.json("body").nullable();
            table.long_text("body_html").nullable();
            table.small_integer("reading_time_minutes").default(1);
            table.boolean("is_mature").default(false);
            table.boolean("comments_enabled").default(true);
            table.string("status").default("draft");
            table.timestamp("published_at").nullable();
            table.timestamp("hidden_at").nullable();
            table.string("hidden_reason").nullable();
            table.timestamps();
            table.soft_deletes();
            table.foreign_id("user_id").constrained().cascade_on_delete();

            table.index(["status", "published_at"]);
        })
        .await
}
