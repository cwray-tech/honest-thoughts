use app::models::{Comment, Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn comments_of(post: &Post) -> String {
    format!("/posts/{}/comments", post.id)
}

fn path(comment: &Comment) -> String {
    format!("/comments/{}", comment.id)
}

async fn only_comment_on(post: &Post) -> laravel::Result<Comment> {
    assert_eq!(count_on(post).await?, 1);

    Comment::query()
        .filter(Comment::post_id.eq(post.id))
        .first_or_fail()
        .await
}

async fn count_on(post: &Post) -> laravel::Result<u64> {
    Comment::query().filter(Comment::post_id.eq(post.id)).count().await
}

#[laravel::test]
async fn a_reader_can_comment_on_a_story(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let reader = User::factory().create().await?;

    app.post(comments_of(&post))
        .acting_as(&reader)
        .form([("body", "  Beautifully put.  ")])
        .await
        .assert_redirect();

    let comment = only_comment_on(&post).await?;
    assert_eq!(comment.user_id, reader.id);
    assert_eq!(comment.parent_id, None);
    assert_eq!(comment.body, "Beautifully put.");

    Ok(())
}

#[laravel::test]
async fn a_reply_to_a_reply_joins_the_top_level_thread(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let thread = create!(Comment::factory() { post: &post }).await?;
    let reply = create!(Comment::factory() { post: &post, parent_id: thread.id }).await?;
    let reader = User::factory().create().await?;

    app.post(comments_of(&post))
        .acting_as(&reader)
        .form([("body", "@someone agreed"), ("reply_to", &reply.id.to_string())])
        .await
        .assert_redirect();

    let answer = Comment::query()
        .filter(Comment::user_id.eq(reader.id))
        .first_or_fail()
        .await?;
    assert_eq!(answer.parent_id, Some(thread.id));

    Ok(())
}

#[laravel::test]
async fn replies_to_unavailable_comments_are_rejected(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let reader = User::factory().create().await?;
    let elsewhere = Comment::factory().create().await?;
    let hidden = create!(Comment::factory() { post: &post, hidden_at: laravel::now() }).await?;
    let mut deleted = create!(Comment::factory() { post: &post }).await?;
    deleted.soft_delete().await?;

    for unavailable in [elsewhere.id, hidden.id, deleted.id, 999_999] {
        app.post(comments_of(&post))
            .from("/")
            .acting_as(&reader)
            .form([("body", "Hi"), ("reply_to", &unavailable.to_string())])
            .await
            .assert_invalid_messages(&[("reply_to", "That comment is no longer available.")]);
    }

    assert_eq!(count_on(&post).await?, 2);

    Ok(())
}

#[laravel::test]
async fn empty_and_overly_long_comments_are_rejected(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let reader = User::factory().create().await?;
    let too_long = "é".repeat(2001);

    for (body, message) in [
        ("   ", "Write something before posting."),
        (&too_long, "The body field must not be greater than 2000 characters."),
    ] {
        app.post(comments_of(&post))
            .from("/")
            .acting_as(&reader)
            .form([("body", body)])
            .await
            .assert_invalid_messages(&[("body", message)]);
    }

    app.post(comments_of(&post))
        .acting_as(&reader)
        .form([("body", "é".repeat(2000))])
        .await
        .assert_redirect();
    assert_eq!(count_on(&post).await?, 1);

    Ok(())
}

#[laravel::test]
async fn readers_cannot_comment_where_comments_are_not_allowed(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let mut deleted = Post::factory().create().await?;
    deleted.soft_delete().await?;

    for post in [
        create!(Post::factory() { comments_enabled: false }).await?,
        Post::factory().draft().create().await?,
        Post::factory().hidden().create().await?,
        Post::factory().mature().create().await?,
    ] {
        app.post(comments_of(&post))
            .acting_as(&reader)
            .form([("body", "Hello")])
            .await
            .assert_forbidden();
    }
    app.post(comments_of(&deleted))
        .acting_as(&reader)
        .form([("body", "Hello")])
        .await
        .assert_not_found();

    assert_eq!(Comment::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let comment = Comment::factory().create().await?;

    app.post(format!("/posts/{}/comments", comment.post_id))
        .form([("body", "Hello")])
        .await
        .assert_redirect_to("/login");
    app.delete(path(&comment)).await.assert_redirect_to("/login");

    assert_eq!(Comment::query().filter(Comment::is_visible()).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_eleventh_comment_within_a_minute_is_refused(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let reader = User::factory().create().await?;
    let send = || {
        app.post(comments_of(&post))
            .acting_as(&reader)
            .form([("body", "Hello")])
    };

    for _ in 0..10 {
        send().await.assert_redirect();
    }
    assert_eq!(send().await.status().as_u16(), 429);
    assert_eq!(count_on(&post).await?, 10);

    Ok(())
}

#[laravel::test]
async fn only_commenters_can_delete_their_comment(app: Application) -> laravel::Result<()> {
    let comment = Comment::factory().create().await?;
    let commenter = User::find_or_fail(comment.user_id).await?;
    let reader = User::factory().create().await?;

    app.delete(path(&comment)).acting_as(&reader).await.assert_forbidden();
    assert!(Comment::find_or_fail(comment.id).await?.deleted_at.is_none());

    app.delete(path(&comment)).acting_as(&commenter).await.assert_redirect();
    assert!(Comment::find_or_fail(comment.id).await?.deleted_at.is_some());

    app.delete(path(&comment))
        .acting_as(&commenter)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_story_offers_only_what_the_viewer_may_do(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let commenter = User::factory().create().await?;
    let post = create!(Post::factory() { author: &author }).await?;
    let thread = create!(Comment::factory() { post: &post, author: &commenter }).await?;
    create!(Comment::factory() { post: &post, author: &author, parent_id: thread.id }).await?;
    let story = format!("/@{}/{}", author.username, post.slug);

    app.get(&story)
        .await
        .assert_dont_see(&commenter.email_hash)
        .assert_inertia()
        .equals("canComment", false)
        .equals("comments.data.0.can_delete", false)
        .equals("comments.data.0.author.username", commenter.username.as_str())
        .equals("comments.data.0.replies.0.is_post_author", true);
    app.get(&story)
        .acting_as(&commenter)
        .await
        .assert_inertia()
        .equals("canComment", true)
        .equals("comments.data.0.can_delete", true)
        .equals("comments.data.0.replies.0.can_delete", false);

    Ok(())
}
