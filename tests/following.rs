use app::models::{Follow, Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn follow_path(author: &User) -> String {
    format!("/@{}/follow", author.username)
}

fn bell_path(author: &User) -> String {
    format!("/@{}/follow/notifications", author.username)
}

async fn only_follow() -> laravel::Result<Follow> {
    assert_eq!(Follow::query().count().await?, 1);

    Follow::query().first_or_fail().await
}

#[laravel::test]
async fn a_reader_can_follow_and_unfollow_an_author(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let author = User::factory().create().await?;
    let someone_else = User::factory().create().await?;

    for _ in 0..2 {
        app.post(follow_path(&author))
            .acting_as(&reader)
            .await
            .assert_redirect();
    }
    let follow = only_follow().await?;
    assert_eq!((follow.follower_id, follow.author_id), (reader.id, author.id));
    assert!(!follow.notify);

    create!(Follow {
        follower: &someone_else,
        author: &author
    })
    .await?;
    app.delete(follow_path(&author))
        .acting_as(&reader)
        .await
        .assert_redirect();
    assert_eq!(only_follow().await?.follower_id, someone_else.id);

    Ok(())
}

#[laravel::test]
async fn a_reader_cannot_follow_themselves(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;

    app.post(follow_path(&reader))
        .from("/")
        .acting_as(&reader)
        .await
        .assert_redirect_back_with_errors(&["author"]);
    app.put(bell_path(&reader))
        .from("/")
        .acting_as(&reader)
        .form([("notify", "1")])
        .await
        .assert_redirect_back_with_errors(&["author"]);
    assert_eq!(Follow::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn guests_must_sign_in(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    app.get("/following").await.assert_redirect_to("/login");
    app.post(follow_path(&author)).await.assert_redirect_to("/login");
    app.put(bell_path(&author)).await.assert_redirect_to("/login");
    app.delete(follow_path(&author)).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_bell_turns_on_and_off_and_survives_following_again(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let author = User::factory().create().await?;
    let ring = |notify: &'static str| {
        app.put(bell_path(&author))
            .acting_as(&reader)
            .form([("notify", notify)])
    };

    ring("1").await.assert_redirect();
    assert!(only_follow().await?.notify);

    app.post(follow_path(&author))
        .acting_as(&reader)
        .await
        .assert_redirect();
    assert!(only_follow().await?.notify);

    ring("0").await.assert_redirect();
    assert!(!only_follow().await?.notify);

    app.put(bell_path(&author))
        .acting_as(&reader)
        .json(json!({}))
        .await
        .assert_invalid(&["notify"]);

    Ok(())
}

#[laravel::test]
async fn a_profile_shows_the_follower_count_without_revealing_followers(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Follow {
        follower: &reader,
        author: &author,
        notify: true
    })
    .await?;
    create!(Follow {
        follower: &other,
        author: &author
    })
    .await?;
    let profile = format!("/@{}", author.username);

    app.get(&profile)
        .acting_as(&reader)
        .await
        .assert_dont_see(&other.username)
        .assert_dont_see(&other.email_hash)
        .assert_dont_see(&author.email_hash)
        .assert_inertia()
        .component("authors/Show")
        .equals("followersCount", 2)
        .equals("follow", json!({ "following": true, "notify": true }));

    app.get(&profile)
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("follow", json!(null));
    app.get(&profile).await.assert_inertia().equals("follow", json!(null));
    app.get("/@nobody").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_profile_lists_only_the_authors_visible_stories(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let visible = create!(Post::factory() { author: &author }).await?;
    create!(Post::factory().draft() { author: &author }).await?;
    create!(Post::factory().hidden() { author: &author }).await?;
    create!(Post::factory().mature() { author: &author }).await?;
    create!(Post::factory() { author: &author })
        .await?
        .soft_delete()
        .await?;
    Post::factory().create().await?;

    app.get(format!("/@{}", author.username))
        .await
        .assert_inertia()
        .equals("author.username", author.username.as_str())
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", visible.id)
        .missing("posts.data.0.author");

    Ok(())
}

#[laravel::test]
async fn a_story_shows_whether_the_reader_follows_its_author(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let post = create!(Post::factory() { author: &author }).await?;

    app.get(format!("/@{}/{}", author.username, post.slug))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("follow", json!({ "following": false, "notify": false }));

    Ok(())
}

#[laravel::test]
async fn the_following_page_lists_visible_stories_from_followed_authors(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let followed = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    create!(Follow {
        follower: &reader,
        author: &followed
    })
    .await?;
    // Someone else following the stranger must not matter to this reader...
    create!(Follow {
        follower: &followed,
        author: &stranger
    })
    .await?;

    let visible = create!(Post::factory() { author: &followed }).await?;
    create!(Post::factory().draft() { author: &followed }).await?;
    create!(Post::factory().hidden() { author: &followed }).await?;
    create!(Post::factory().mature() { author: &followed }).await?;
    create!(Post::factory() { author: &followed })
        .await?
        .soft_delete()
        .await?;
    create!(Post::factory() { author: &stranger }).await?;

    app.get("/following")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("Following")
        .equals("tab", "stories")
        .has_count("stories.data", 1)
        .equals("stories.data.0.id", visible.id)
        .equals("stories.data.0.author.username", followed.username.as_str());

    Ok(())
}

#[laravel::test]
async fn the_authors_tab_lists_followed_authors_with_their_bell(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let author = User::factory().create().await?;
    create!(Follow {
        follower: &reader,
        author: &author,
        notify: true
    })
    .await?;
    create!(Follow {
        follower: &author,
        author: &reader
    })
    .await?;

    app.get("/following?tab=authors")
        .acting_as(&reader)
        .await
        .assert_dont_see(&author.email_hash)
        .assert_inertia()
        .equals("tab", "authors")
        .has_count("authors", 1)
        .equals("authors.0.username", author.username.as_str())
        .equals("authors.0.follow", json!({ "following": true, "notify": true }));
    app.get("/following?tab=nonsense")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("tab", "stories");

    Ok(())
}
