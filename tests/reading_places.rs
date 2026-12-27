use app::models::{Post, PostStatus, ReadingPlace, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn story_with_pages(count: usize) -> Value {
    let text = vec!["word"; 1_500].join(" ");
    let page = json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] });

    json!({ "type": "doc", "content": vec![page; count] })
}

fn place_in(post: &Post) -> String {
    format!("/posts/{}/reading-place", post.id)
}

async fn url(post: &Post) -> laravel::Result<String> {
    let author = User::find_or_fail(post.user_id).await?;

    Ok(format!("/@{}/{}", author.username, post.slug))
}

async fn long_story() -> laravel::Result<Post> {
    create!(Post::factory() { body: story_with_pages(5) }).await
}

async fn saved_pages(reader: &User) -> laravel::Result<Vec<u32>> {
    let places = ReadingPlace::query()
        .filter(ReadingPlace::user_id.eq(reader.id))
        .get()
        .await?;

    Ok(places.iter().map(|place| place.page).collect())
}

#[laravel::test]
async fn a_reader_continues_from_the_last_page_they_opened(app: Application) -> laravel::Result<()> {
    let post = long_story().await?;
    let reader = User::factory().create().await?;

    // Going back to the first page keeps the place...
    for (page, expected) in [(1, vec![]), (4, vec![4]), (3, vec![3]), (1, vec![3])] {
        app.put(place_in(&post))
            .acting_as(&reader)
            .json(json!({ "page": page }))
            .await
            .assert_no_content();
        assert_eq!(saved_pages(&reader).await?, expected);
    }

    app.get(url(&post).await?)
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("pageToContinue", 3)
        .equals("canKeepPlace", true);
    app.get(format!("{}/2", url(&post).await?))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("pageToContinue", None::<u32>);
    app.get("/reading")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .component("Reading")
        .has_count("places.data", 1)
        .equals("places.data.0.post.id", post.id)
        .equals("places.data.0.page", 3)
        .equals("places.data.0.pages_count", 5)
        .missing("places.data.0.post.author.email_hash");

    Ok(())
}

#[laravel::test]
async fn finishing_a_story_forgets_only_the_readers_own_place(app: Application) -> laravel::Result<()> {
    let post = long_story().await?;
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    for user in [&reader, &other] {
        create!(ReadingPlace {
            user: user,
            post: &post,
            page: 5
        })
        .await?;
    }

    app.delete(place_in(&post)).acting_as(&reader).await.assert_no_content();
    assert!(saved_pages(&reader).await?.is_empty());
    assert_eq!(saved_pages(&other).await?, [5]);

    Ok(())
}

#[laravel::test]
async fn a_place_past_the_end_of_a_shortened_story_leads_to_its_last_page(app: Application) -> laravel::Result<()> {
    let mut post = long_story().await?;
    let reader = User::factory().create().await?;
    create!(ReadingPlace {
        user: &reader,
        post: &post,
        page: 5
    })
    .await?;

    for (pages, offered, listed) in [(3, Some(3), 3), (1, None, 1)] {
        update!(post {
            body: story_with_pages(pages)
        })
        .await?;

        app.get(url(&post).await?)
            .acting_as(&reader)
            .await
            .assert_inertia()
            .equals("pageToContinue", offered);
        app.get("/reading")
            .acting_as(&reader)
            .await
            .assert_inertia()
            .equals("places.data.0.page", listed)
            .equals("places.data.0.pages_count", pages);
    }

    Ok(())
}

#[laravel::test]
async fn saving_a_page_the_author_just_removed_keeps_the_last_page(app: Application) -> laravel::Result<()> {
    let post = long_story().await?;
    let short = Post::factory().create().await?;
    let reader = User::factory().create().await?;

    for story in [&post, &short] {
        app.put(place_in(story))
            .acting_as(&reader)
            .json(json!({ "page": 40 }))
            .await
            .assert_no_content();
    }
    assert_eq!(saved_pages(&reader).await?, [5]);

    app.put(place_in(&post))
        .acting_as(&reader)
        .json(json!({ "page": 0 }))
        .await
        .assert_invalid(&["page"]);

    Ok(())
}

#[laravel::test]
async fn places_are_private_to_the_reader(app: Application) -> laravel::Result<()> {
    let post = long_story().await?;
    let author = User::find_or_fail(post.user_id).await?;
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(ReadingPlace {
        user: &reader,
        post: &post,
        page: 4
    })
    .await?;

    for user in [&author, &other] {
        app.get(url(&post).await?)
            .acting_as(user)
            .await
            .assert_inertia()
            .equals("pageToContinue", None::<u32>);
        app.get("/reading")
            .acting_as(user)
            .await
            .assert_inertia()
            .has_count("places.data", 0);
    }
    app.get(url(&post).await?)
        .await
        .assert_inertia()
        .equals("pageToContinue", None::<u32>)
        .equals("canKeepPlace", false);

    Ok(())
}

#[laravel::test]
async fn a_place_never_reveals_a_story_the_reader_can_no_longer_open(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let mut unpublished = long_story().await?;
    let mut hidden = long_story().await?;
    let mut mature = long_story().await?;
    let mut deleted = long_story().await?;
    for post in [&unpublished, &hidden, &mature, &deleted] {
        create!(ReadingPlace {
            user: &reader,
            post: post,
            page: 2
        })
        .await?;
    }
    app.get("/reading")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("places.data", 4);

    update!(unpublished {
        status: PostStatus::Draft
    })
    .await?;
    update!(hidden {
        status: PostStatus::Hidden
    })
    .await?;
    update!(mature { is_mature: true }).await?;
    deleted.soft_delete().await?;

    app.get("/reading")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has_count("places.data", 0);
    for post in [&unpublished, &hidden, &mature] {
        app.put(place_in(post))
            .acting_as(&reader)
            .json(json!({ "page": 3 }))
            .await
            .assert_forbidden();
    }
    app.put(place_in(&deleted))
        .acting_as(&reader)
        .json(json!({ "page": 3 }))
        .await
        .assert_not_found();
    assert_eq!(saved_pages(&reader).await?, [2, 2, 2, 2]);

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let post = long_story().await?;

    app.get("/reading").await.assert_redirect_to("/login");
    app.put(place_in(&post))
        .form([("page", "2")])
        .await
        .assert_redirect_to("/login");
    app.delete(place_in(&post)).await.assert_redirect_to("/login");
    assert_eq!(ReadingPlace::query().count().await?, 0);

    Ok(())
}
