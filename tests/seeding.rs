use app::models::{Comment, Follow, Notification, Post, PostStatus, Reaction, User};
use app::seeders;
use app::services::email_hash;
use laravel::testing::prelude::*;

async fn counts() -> laravel::Result<[u64; 6]> {
    Ok([
        User::query().count().await?,
        Post::query().count().await?,
        Comment::query().count().await?,
        Reaction::query().count().await?,
        Follow::query().count().await?,
        Notification::query().count().await?,
    ])
}

#[laravel::test]
async fn the_seeders_fill_a_fresh_install_and_can_add_to_an_existing_one(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let seeded = counts().await?;
    assert!(seeded.iter().all(|count| *count > 5), "{seeded:?}");
    let fox = User::query()
        .filter(User::username.eq("quietfox"))
        .first_or_fail()
        .await?;
    assert_eq!(fox.email_hash, email_hash::make("test@example.com").await?);
    assert!(Post::query().filter(Post::user_id.eq(fox.id)).exists().await?);
    assert!(
        !Comment::query()
            .filter(Comment::created_at.gt(laravel::now()))
            .exists()
            .await?
    );

    let post = Post::query()
        .filter(Post::status.eq(PostStatus::Published))
        .order_by(Post::published_at.desc())
        .with(Post::author)
        .first_or_fail()
        .await?;
    app.get("/")
        .acting_as(&*post.author)
        .await
        .assert_ok()
        .assert_see(&post.title);
    app.get(format!("/@{}/{}", post.author.username, post.slug))
        .await
        .assert_ok();

    app.seed(seeders::starter_content).await;
    assert_eq!(counts().await?, seeded);

    Ok(())
}
