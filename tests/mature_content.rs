use app::models::{Post, User};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn confirming_opens_the_story_the_reader_came_from(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let post = Post::factory().mature().create().await?;
    let author = User::find_or_fail(post.user_id).await?;
    let story = format!("/@{}/{}", author.username, post.slug);

    app.get(&story)
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("posts/MatureGate");
    app.get(format!("/mature-content?return_to={story}"))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("MatureContent")
        .equals("returnTo", story.as_str())
        .equals("confirmed", false);

    app.post("/mature-content")
        .acting_as(&reader)
        .form([("confirm", "on"), ("return_to", story.as_str())])
        .await
        .assert_redirect_to(&story);

    let reader = User::find_or_fail(reader.id).await?;
    assert!(reader.can_view_mature_content());
    app.get(&story)
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("posts/Show");
    app.get("/mature-content")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("confirmed", true)
        .equals("returnTo", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_reader_must_tick_the_confirmation(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;

    for input in [json!({}), json!({ "confirm": false })] {
        app.post("/mature-content")
            .acting_as(&reader)
            .json(input)
            .await
            .assert_invalid(&["confirm"]);
    }
    assert!(!User::find_or_fail(reader.id).await?.can_view_mature_content());

    app.get("/mature-content").await.assert_redirect_to("/login");
    app.post("/mature-content").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn confirming_never_leads_to_another_site(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;

    for elsewhere in [
        "https://evil.test",
        "//evil.test",
        "/\\evil.test",
        "/\t/evil.test",
        "evil.test",
    ] {
        app.post("/mature-content")
            .acting_as(&reader)
            .form([("confirm", "on"), ("return_to", elsewhere)])
            .await
            .assert_redirect_to("/");
    }
    app.get("/mature-content?return_to=//evil.test")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("returnTo", json!(null));

    Ok(())
}
