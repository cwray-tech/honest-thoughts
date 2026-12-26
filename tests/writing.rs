use std::sync::Arc;

use app::models::{Post, PostStatus, User};
use app::services::moderation::{ContentModerator, Verdict};
use async_trait::async_trait;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn paragraph(content: Value) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": content }] })
}

fn path(post: &Post) -> String {
    format!("/write/{}", post.id)
}

async fn author_of(post: &Post) -> laravel::Result<User> {
    User::find_or_fail(post.user_id).await
}

async fn fresh(post: &Post) -> laravel::Result<Post> {
    Post::find_or_fail(post.id).await
}

struct FixedModerator(Verdict);

#[async_trait]
impl ContentModerator for FixedModerator {
    async fn moderate(&self, _post: &Post) -> laravel::Result<Verdict> {
        Ok(self.0.clone())
    }
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get("/write").await.assert_redirect_to("/login");
    app.post("/write").await.assert_redirect_to("/login");
    app.delete(path(&post)).await.assert_redirect_to("/login");
    assert!(fresh(&post).await?.deleted_at.is_none());

    Ok(())
}

#[laravel::test]
async fn authors_only_see_their_own_stories(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let mine = create!(Post::factory().draft() { author: &author }).await?;
    create!(Post::factory() { author: &author })
        .await?
        .soft_delete()
        .await?;
    Post::factory().create().await?;

    app.get("/write")
        .acting_as(&author)
        .await
        .assert_inertia()
        .component("write/Index")
        .has_count("stories", 1)
        .equals("stories.0.id", mine.id);

    Ok(())
}

#[laravel::test]
async fn starting_a_story_creates_an_empty_draft(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let response = app.post("/write").acting_as(&author).await;
    let post = Post::query()
        .filter(Post::user_id.eq(author.id))
        .first_or_fail()
        .await?;

    response.assert_redirect_to(format!("/write/{}/edit", post.id));
    assert_eq!(post.status, PostStatus::Draft);
    assert_eq!(post.title, "");
    assert!(post.slug.starts_with("untitled-"));

    app.get(format!("/write/{}/edit", post.id))
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_inertia()
        .component("write/Edit")
        .equals("story.id", post.id);

    Ok(())
}

#[laravel::test]
async fn autosave_stores_the_title_and_the_rendered_body(app: Application) -> laravel::Result<()> {
    let post = Post::factory().blank().create().await?;
    let body = paragraph(json!([{ "type": "text", "text": "I never liked jazz." }]));

    app.patch(path(&post))
        .acting_as(&author_of(&post).await?)
        .json(json!({ "title": "  A Confession ", "body": body }))
        .await
        .assert_ok()
        .assert_json_path("excerpt", "I never liked jazz.");

    let post = fresh(&post).await?;
    assert_eq!(post.title, "A Confession");
    assert_eq!(post.body, Some(body));
    assert_eq!(post.body_html.as_deref(), Some("<p>I never liked jazz.</p>"));
    assert!(post.slug.starts_with("a-confession-"));

    Ok(())
}

/// The PHP app saves this as `I<strong>really</strong>mean it`: its `TrimStrings` middleware
/// trims every text in the document.
#[laravel::test]
async fn autosave_keeps_the_spaces_around_bold_words(app: Application) -> laravel::Result<()> {
    let post = Post::factory().blank().create().await?;
    let body = paragraph(json!([
        { "type": "text", "text": "I " },
        { "type": "text", "text": "really", "marks": [{ "type": "bold" }] },
        { "type": "text", "text": " " },
        { "type": "text", "text": "mean", "marks": [{ "type": "italic" }] },
        { "type": "text", "text": " it" },
    ]));

    app.patch(path(&post))
        .acting_as(&author_of(&post).await?)
        .json(json!({ "body": body }))
        .await
        .assert_ok();

    assert_eq!(
        fresh(&post).await?.body_html.as_deref(),
        Some("<p>I <strong>really</strong> <em>mean</em> it</p>")
    );

    Ok(())
}

#[laravel::test]
async fn autosave_changes_only_what_it_is_sent(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() { slug: "original-slug", body_html: "<p>Kept</p>" }).await?;

    app.patch(path(&post))
        .acting_as(&author_of(&post).await?)
        .json(json!({ "title": "A brand new title" }))
        .await
        .assert_ok();

    let post = fresh(&post).await?;
    assert_eq!(post.title, "A brand new title");
    assert_eq!(post.slug, "original-slug", "a published story keeps its address");
    assert_eq!(post.body_html.as_deref(), Some("<p>Kept</p>"));

    Ok(())
}

#[laravel::test]
async fn autosave_rejects_bodies_that_are_not_stories(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let author = author_of(&post).await?;
    let save = |body: Value| app.patch(path(&post)).acting_as(&author).json(json!({ "body": body }));

    save(json!({ "type": "html", "content": [] }))
        .await
        .assert_invalid(&["body.type"]);
    save(paragraph(json!([{ "type": "text", "text": "a".repeat(512_000) }])))
        .await
        .assert_invalid(&["body"]);

    Ok(())
}

#[laravel::test]
async fn a_deeply_nested_body_is_saved_and_loaded_or_refused(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    // 49 quotes are the 100 levels of JSON that MySQL stores...
    for (depth, is_saved) in [
        (20, true),
        (49, true),
        (50, false),
        (60, false),
        (1_000, false),
        (20_000, false),
    ] {
        let post = create!(Post::factory().draft() { author: &author }).await?;
        let nested = format!(
            r#"{{"body":{{"type":"doc","content":[{}{}]}}}}"#,
            r#"{"type":"blockquote","content":["#.repeat(depth),
            "]}".repeat(depth)
        );
        let status = app
            .patch(path(&post))
            .acting_as(&author)
            .header("content-type", "application/json")
            .header("accept", "application/json")
            .body(nested)
            .await
            .status()
            .as_u16();

        assert_eq!(status == 200, is_saved, "{depth} levels responded with {status}");
        assert!(status < 500, "{depth} levels responded with {status}");
        app.get("/write").acting_as(&author).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn intruders_cannot_open_or_change_a_story(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let intruder = User::factory().create().await?;
    let edit = format!("{}/edit", path(&post));
    let publish = format!("{}/publish", path(&post));

    app.get(&edit).acting_as(&intruder).await.assert_forbidden();
    app.patch(path(&post))
        .acting_as(&intruder)
        .json(json!({ "title": "Hacked" }))
        .await
        .assert_forbidden();
    app.delete(path(&post)).acting_as(&intruder).await.assert_forbidden();
    app.post(&publish)
        .acting_as(&intruder)
        .json(json!({ "is_mature": false }))
        .await
        .assert_forbidden();
    app.delete(&publish).acting_as(&intruder).await.assert_forbidden();

    let after = fresh(&post).await?;
    assert_eq!(after.title, post.title);
    assert_eq!(after.status, PostStatus::Published);
    assert!(after.deleted_at.is_none());

    Ok(())
}

#[laravel::test]
async fn a_deleted_story_is_gone_for_its_author_too(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let author = author_of(&post).await?;
    let publish = format!("{}/publish", path(&post));

    app.delete(path(&post))
        .acting_as(&author)
        .await
        .assert_redirect_to("/write");
    assert!(fresh(&post).await?.deleted_at.is_some());

    app.get(format!("{}/edit", path(&post)))
        .acting_as(&author)
        .await
        .assert_not_found();
    app.patch(path(&post))
        .acting_as(&author)
        .json(json!({ "title": "Back" }))
        .await
        .assert_not_found();
    app.delete(path(&post)).acting_as(&author).await.assert_not_found();
    app.post(&publish)
        .acting_as(&author)
        .json(json!({ "is_mature": false }))
        .await
        .assert_not_found();
    app.delete(&publish).acting_as(&author).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn publishing_makes_the_story_public(app: Application) -> laravel::Result<()> {
    let post = Post::factory().draft().create().await?;
    let author = author_of(&post).await?;
    let story = format!("/@{}/{}", author.username, post.slug);
    app.get(&story).await.assert_not_found();

    app.post(format!("{}/publish", path(&post)))
        .acting_as(&author)
        .form([
            ("is_mature", "0"),
            ("comments_enabled", "0"),
            ("share_quote", "  One   line "),
        ])
        .await
        .assert_redirect_to(&story);

    let post = fresh(&post).await?;
    assert_eq!(post.status, PostStatus::Published);
    assert!(post.published_at.is_some());
    assert!(!post.comments_enabled);
    assert_eq!(post.share_quote.as_deref(), Some("One line"));
    app.get(&story).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn publishing_requires_a_title_and_some_writing(app: Application) -> laravel::Result<()> {
    let untitled = create!(Post::factory().blank() { excerpt: "Some words" }).await?;
    let unwritten = create!(Post::factory().blank() { title: "A title" }).await?;

    for (post, field) in [(untitled, "title"), (unwritten, "body")] {
        app.post(format!("{}/publish", path(&post)))
            .from("/write")
            .acting_as(&author_of(&post).await?)
            .form([("is_mature", "0")])
            .await
            .assert_redirect_back_with_errors(&[field]);

        assert_eq!(fresh(&post).await?.status, PostStatus::Draft);
    }

    Ok(())
}

#[laravel::test]
async fn the_moderator_can_force_the_mature_label(app: Application) -> laravel::Result<()> {
    app.swap_as(Arc::new(FixedModerator(Verdict {
        is_mature: true,
        held_because: None,
    })) as Arc<dyn ContentModerator>);
    let post = Post::factory().draft().create().await?;

    app.post(format!("{}/publish", path(&post)))
        .acting_as(&author_of(&post).await?)
        .form([("is_mature", "0")])
        .await
        .assert_redirect();

    let post = fresh(&post).await?;
    assert_eq!(post.status, PostStatus::Published);
    assert!(post.is_mature);

    Ok(())
}

#[laravel::test]
async fn the_moderator_can_hold_a_story_for_review(app: Application) -> laravel::Result<()> {
    let verdict = Verdict {
        is_mature: false,
        held_because: Some("Possible illegal content".to_owned()),
    };
    app.swap_as(Arc::new(FixedModerator(verdict)) as Arc<dyn ContentModerator>);
    let post = Post::factory().draft().create().await?;
    let author = author_of(&post).await?;
    let publish = format!("{}/publish", path(&post));

    app.post(&publish)
        .acting_as(&author)
        .form([("is_mature", "0")])
        .await
        .assert_redirect_to("/write");

    let post = fresh(&post).await?;
    assert_eq!(post.status, PostStatus::Hidden);
    assert_eq!(post.hidden_reason.as_deref(), Some("Possible illegal content"));

    // The author can't publish it again themselves...
    app.post(&publish)
        .acting_as(&author)
        .form([("is_mature", "0")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn unpublishing_moves_a_story_back_to_drafts(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.delete(format!("{}/publish", path(&post)))
        .acting_as(&author_of(&post).await?)
        .await
        .assert_redirect();
    assert_eq!(fresh(&post).await?.status, PostStatus::Draft);

    let hidden = Post::factory().hidden().create().await?;
    app.delete(format!("{}/publish", path(&hidden)))
        .acting_as(&author_of(&hidden).await?)
        .await
        .assert_forbidden();

    Ok(())
}
