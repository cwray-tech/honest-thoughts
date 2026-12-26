use std::sync::Arc;

use app::actions::notifications;
use app::jobs::NotifyFollowersOfNewStory;
use app::models::{Follow, Notification, Post, StoryPublished, User};
use app::services::moderation::{ContentModerator, Verdict};
use async_trait::async_trait;
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;
use serde_json::json;

struct HoldEverything;

#[async_trait]
impl ContentModerator for HoldEverything {
    async fn moderate(&self, _post: &Post) -> laravel::Result<Verdict> {
        Ok(Verdict {
            is_mature: false,
            held_because: Some("Possible illegal content".to_owned()),
        })
    }
}

async fn author_of(post: &Post) -> laravel::Result<User> {
    User::find_or_fail(post.user_id).await
}

async fn subscribe(reader: &User, author: &User) -> laravel::Result<()> {
    create!(Follow {
        follower: reader,
        author: author,
        notify: true
    })
    .await?;

    Ok(())
}

async fn publish(app: &Application, author: &User, post: &Post, is_mature: &'static str) {
    app.post(format!("/write/{}/publish", post.id))
        .acting_as(author)
        .form([("is_mature", is_mature)])
        .await
        .assert_redirect();
}

/// Announces a story to the reader and returns the notification.
async fn notify(reader: &User, post: &Post) -> laravel::Result<Notification> {
    notifications::announce(&StoryPublished::new(post, &author_of(post).await?), [reader.id]).await?;

    Notification::query()
        .filter(Notification::is_for(reader))
        .order_by(Notification::id.desc())
        .first_or_fail()
        .await
}

async fn inbox_size(reader: &User) -> laravel::Result<u64> {
    Notification::query().filter(Notification::is_for(reader)).count().await
}

#[laravel::test]
async fn publishing_notifies_only_followers_who_turned_the_bell_on(app: Application) -> laravel::Result<()> {
    let post = Post::factory().draft().create().await?;
    let author = author_of(&post).await?;
    let subscriber = User::factory().create().await?;
    let follower = User::factory().create().await?;
    let elsewhere = User::factory().create().await?;
    subscribe(&subscriber, &author).await?;
    subscribe(&elsewhere, &follower).await?;
    create!(Follow {
        follower: &follower,
        author: &author
    })
    .await?;

    publish(&app, &author, &post, "0").await;

    assert_eq!(Notification::query().count().await?, 1);
    let notification = Notification::query()
        .filter(Notification::is_for(&subscriber))
        .first_or_fail()
        .await?;
    assert!(notification.read_at.is_none());
    assert_eq!(notification.r#type, "App\\Notifications\\StoryPublished");
    assert_eq!(
        serde_json::to_value(&notification.data.0).unwrap(),
        json!({
            "post_id": post.id,
            "title": post.title,
            "excerpt": post.excerpt,
            "slug": post.slug,
            "author": { "name": author.name, "username": author.username },
        }),
        "only public details are stored"
    );

    Ok(())
}

#[laravel::test]
async fn republishing_does_not_notify_again(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let post = Post::factory().draft().create().await?;
    let author = author_of(&post).await?;

    publish(&app, &author, &post, "0").await;
    app.delete(format!("/write/{}/publish", post.id))
        .acting_as(&author)
        .await
        .assert_redirect();
    publish(&app, &author, &post, "0").await;

    queue.assert_pushed_times::<NotifyFollowersOfNewStory>(1);

    Ok(())
}

#[laravel::test]
async fn a_story_held_for_review_notifies_nobody(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    app.swap_as(Arc::new(HoldEverything) as Arc<dyn ContentModerator>);
    let post = Post::factory().draft().create().await?;

    publish(&app, &author_of(&post).await?, &post, "0").await;

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn a_story_withdrawn_before_the_job_runs_notifies_nobody(app: Application) -> laravel::Result<()> {
    let subscriber = User::factory().create().await?;
    let draft = Post::factory().draft().create().await?;
    let mut deleted = Post::factory().create().await?;
    deleted.soft_delete().await?;

    for post in [draft, deleted] {
        subscribe(&subscriber, &author_of(&post).await?).await?;
        app.job(NotifyFollowersOfNewStory { post }).await.assert_succeeded();
    }
    assert_eq!(inbox_size(&subscriber).await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_mature_story_only_notifies_readers_who_opted_in(app: Application) -> laravel::Result<()> {
    let post = Post::factory().draft().create().await?;
    let author = author_of(&post).await?;
    let adult = User::factory().viewing_mature_content().create().await?;
    let reader = User::factory().create().await?;
    subscribe(&adult, &author).await?;
    subscribe(&reader, &author).await?;

    publish(&app, &author, &post, "1").await;

    assert_eq!(inbox_size(&adult).await?, 1);
    assert_eq!(inbox_size(&reader).await?, 0);

    Ok(())
}

#[laravel::test]
async fn readers_see_their_own_notifications_and_the_unread_count(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let post = Post::factory().create().await?;
    notify(&reader, &post).await?;
    notify(&User::factory().create().await?, &post).await?;

    app.get("/notifications")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("Notifications")
        .equals("notifications.unread_count", 1)
        .has_count("inbox.data", 1)
        .equals("inbox.data.0.data.title", post.title.as_str())
        .equals("inbox.data.0.read_at", json!(null));
    app.get("/notifications").await.assert_redirect_to("/login");
    app.get("/")
        .await
        .assert_inertia()
        .equals("notifications.unread_count", 0);

    Ok(())
}

#[laravel::test]
async fn recent_notifications_are_only_loaded_when_asked_for(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    for _ in 0..6 {
        notify(&reader, &Post::factory().create().await?).await?;
    }

    let page = app.get("/").acting_as(&reader).await.assert_inertia();
    page.equals("notifications.unread_count", 6)
        .missing("notifications.recent");
    page.reload_only(&["notifications"])
        .await
        .equals("notifications.unread_count", 6)
        .has_count("notifications.recent", 5);

    Ok(())
}

#[laravel::test]
async fn opening_a_notification_marks_it_read_and_goes_to_the_story(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let post = Post::factory().create().await?;
    let mut notification = notify(&reader, &post).await?;
    let open = format!("/notifications/{}/read", notification.id);

    app.post(&open).acting_as(&intruder).await.assert_not_found();
    assert!(Notification::find_or_fail(notification.id).await?.read_at.is_none());
    app.post("/notifications/nonsense/read")
        .acting_as(&reader)
        .await
        .assert_not_found();

    let story = format!("/@{}/{}", author_of(&post).await?.username, post.slug);
    app.post(&open).acting_as(&reader).await.assert_redirect_to(&story);
    assert!(Notification::find_or_fail(notification.id).await?.read_at.is_some());

    // Opening it again keeps the time it was first read...
    let first_read_at = laravel::now().timestamp() - 3.hours();
    update!(notification { read_at: first_read_at }).await?;
    app.post(&open).acting_as(&reader).await.assert_redirect_to(&story);
    assert_eq!(
        Notification::find_or_fail(notification.id)
            .await?
            .read_at
            .map(|at| at.as_second()),
        Some(first_read_at.as_second())
    );

    Ok(())
}

#[laravel::test]
async fn readers_can_mark_all_their_notifications_read(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    let post = Post::factory().create().await?;
    notify(&reader, &post).await?;
    notify(&reader, &Post::factory().create().await?).await?;
    let untouched = notify(&other, &post).await?;

    app.post("/notifications/read-all")
        .acting_as(&reader)
        .await
        .assert_redirect();

    let unread = Notification::query().filter(Notification::is_unread()).get().await?;
    assert_eq!(unread.iter().map(|it| it.id).collect::<Vec<_>>(), [untouched.id]);

    Ok(())
}
