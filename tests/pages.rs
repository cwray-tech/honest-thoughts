use app::models::{Comment, Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn url(author: &User, post: &Post) -> String {
    format!("/@{}/{}", author.username, post.slug)
}

#[laravel::test]
async fn the_feed_lists_only_stories_the_reader_may_see(app: Application) -> laravel::Result<()> {
    let visible = Post::factory().create().await?;
    Post::factory().draft().create().await?;
    Post::factory().mature().create().await?;
    Post::factory().create().await?.soft_delete().await?;

    let reader = User::factory().create().await?;
    app.get("/")
        .acting_as(&reader)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Feed")
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", visible.id)
        .missing("posts.data.0.author.email_hash");

    let opted_in = User::factory().viewing_mature_content().create().await?;
    app.get("/")
        .acting_as(&opted_in)
        .await
        .assert_inertia()
        .has_count("posts.data", 2);

    Ok(())
}

#[laravel::test]
async fn guests_see_the_landing_page_instead_of_stories(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_dont_see(&post.title)
        .assert_inertia()
        .component("Landing")
        .missing("posts");

    Ok(())
}

#[laravel::test]
async fn a_story_opens_only_under_its_own_author(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let other = User::factory().create().await?;
    let post = create!(Post::factory() { author: &author }).await?;

    app.get(url(&author, &post))
        .await
        .assert_ok()
        .assert_inertia()
        .component("posts/Show")
        .equals("post.id", post.id);
    app.get(url(&other, &post)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_soft_deleted_story_keeps_its_row_but_responds_with_404(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let mut post = create!(Post::factory() { author: &author }).await?;
    post.soft_delete().await?;

    app.get(url(&author, &post)).await.assert_not_found();
    app.get(url(&author, &post)).acting_as(&author).await.assert_not_found();
    assert!(Post::query().filter(Post::id.eq(post.id)).exists().await?);

    Ok(())
}

#[laravel::test]
async fn only_the_author_can_open_a_draft(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let draft = create!(Post::factory().draft() { author: &author }).await?;

    app.get(url(&author, &draft)).await.assert_not_found();
    app.get(url(&author, &draft)).acting_as(&author).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_mature_story_is_gated_without_leaking_its_text(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post =
        create!(Post::factory().mature() { author: &author, title: "Secret title", body_html: "<p>Secret text</p>" })
            .await?;

    app.get(url(&author, &post))
        .await
        .assert_dont_see("Secret text")
        .assert_dont_see("Secret title")
        .assert_inertia()
        .component("posts/MatureGate");

    Ok(())
}

#[laravel::test]
async fn removed_comments_hide_their_text_and_stay_only_with_replies(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = create!(Post::factory() { author: &author }).await?;

    let mut answered = create!(Comment::factory() { post: &post, body: "removed text" }).await?;
    create!(Comment::factory() { post: &post, parent_id: answered.id, body: "a reply" }).await?;
    answered.soft_delete().await?;
    create!(Comment::factory() { post: &post, body: "nobody replied" })
        .await?
        .soft_delete()
        .await?;
    create!(Comment::factory() { post: &post, body: "moderated", hidden_at: laravel::now() }).await?;

    app.get(url(&author, &post))
        .await
        .assert_dont_see("removed text")
        .assert_inertia()
        .equals("commentsCount", 1)
        .has_count("comments.data", 1)
        .equals("comments.data.0.is_removed", true)
        .equals("comments.data.0.body", None::<String>)
        .equals("comments.data.0.author", None::<String>)
        .equals("comments.data.0.replies.0.body", "a reply");

    Ok(())
}

#[laravel::test]
async fn secrets_never_reach_the_page(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        two_factor_secret: "secret-value",
        two_factor_recovery_codes: "recovery-value",
        two_factor_confirmed_at: None::<Timestamp>,
    })
    .await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_dont_see("secret-value")
        .assert_dont_see("recovery-value")
        .assert_inertia()
        .equals("auth.user.username", &user.username)
        .missing("auth.user.password");

    Ok(())
}

#[laravel::test]
async fn guests_can_read_the_legal_pages(app: Application) -> laravel::Result<()> {
    app.get("/privacy")
        .await
        .assert_ok()
        .assert_inertia()
        .component("legal/Privacy");
    app.get("/terms")
        .await
        .assert_ok()
        .assert_inertia()
        .component("legal/Terms");

    Ok(())
}
