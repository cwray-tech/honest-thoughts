use app::actions::share_images::{self, headline, site_address};
use app::models::{Post, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn story_path(post: &Post) -> laravel::Result<String> {
    let author = User::find_or_fail(post.user_id).await?;

    Ok(format!("/@{}/{}", author.username, post.slug))
}

fn assert_is_card(png: &[u8]) {
    let image = image::load_from_memory(png)
        .expect("the response is an image")
        .to_rgb8();

    assert_eq!(image.dimensions(), (1200, 630));
    assert!(
        image.pixels().any(|pixel| pixel.0 == [0x17; 3]),
        "the headline is drawn"
    );
}

#[laravel::test]
async fn a_published_story_has_an_image(app: Application) -> laravel::Result<()> {
    let mut post = Post::factory().create().await?;
    let path = format!("{}/share-image.png", story_path(&post).await?);

    let first = app.get(&path).await;
    first
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "public, max-age=86400");
    assert_is_card(first.bytes());
    assert_eq!(app.get(&path).await.bytes(), first.bytes());

    // A new quote gets a new image and a new address in the tags...
    let version = share_images::version_of(&post);
    update!(post {
        share_quote: "Some honest words."
    })
    .await?;
    assert_ne!(app.get(&path).await.bytes(), first.bytes());
    assert_ne!(share_images::version_of(&post), version);

    Ok(())
}

#[laravel::test]
async fn stories_guests_cannot_read_have_no_image(app: Application) -> laravel::Result<()> {
    let mut deleted = Post::factory().create().await?;
    deleted.soft_delete().await?;

    for post in [
        Post::factory().draft().create().await?,
        Post::factory().hidden().create().await?,
        Post::factory().mature().create().await?,
        deleted,
    ] {
        app.get(format!("{}/share-image.png", story_path(&post).await?))
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn the_site_has_an_image(app: Application) {
    let response = app.get("/share-image.png").await;

    response.assert_ok().assert_header("content-type", "image/png");
    assert_is_card(response.bytes());
}

#[test]
fn the_image_leads_with_the_quote_when_there_is_one() {
    assert_eq!(
        headline("My title", Some("  \"Say   it plainly.\"  ")),
        "“Say it plainly.”"
    );
    assert_eq!(headline("My title", Some("…and then I left —")), "“…and then I left —”");
    assert_eq!(headline(" My  title ", Some(" ")), "My title");
    assert_eq!(headline("My title", None), "My title");
}

#[test]
fn the_image_shows_the_address_without_its_scheme() {
    assert_eq!(
        site_address("https://www.honestthoughts.example"),
        "honestthoughts.example"
    );
    assert_eq!(site_address("http://localhost:8000/"), "localhost");
}

#[test]
fn any_headline_can_be_drawn() {
    for headline in [
        String::new(),
        "word ".repeat(200),
        "x".repeat(280),
        "Ünïcode 🙂 مرحبا".to_owned(),
    ] {
        assert!(share_images::draw(&headline, "honestthoughts.example").is_ok());
    }
}

#[laravel::test]
async fn a_story_points_link_previews_to_its_image(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() { title: "Plain words", excerpt: "How it began." }).await?;
    let path = story_path(&post).await?;

    app.get(&path)
        .await
        .assert_see("<meta property=\"og:type\" content=\"article\">")
        .assert_see("<meta property=\"og:title\" content=\"Plain words\">")
        .assert_see("<meta name=\"description\" content=\"How it began.\">")
        .assert_see(&format!(
            "{path}/share-image.png?v={}\">",
            share_images::version_of(&post)
        ))
        .assert_see("<meta name=\"twitter:card\" content=\"summary_large_image\">");

    Ok(())
}

#[laravel::test]
async fn other_pages_use_the_sites_link_preview(app: Application) -> laravel::Result<()> {
    let mature = create!(Post::factory().mature() { title: "Not for everyone" }).await?;
    let author = create!(User::factory() { name: "Night Owl", bio: "I write about   leaving the city." }).await?;

    app.get("/?page=2")
        .await
        .assert_see("<meta name=\"description\" content=\"Write honestly under a pen name.")
        .assert_see("<meta property=\"og:type\" content=\"website\">")
        .assert_see("/share-image.png\">")
        .assert_see("<link rel=\"canonical\" href=\"")
        .assert_dont_see("canonical\" href=\"http://localhost/?");
    app.get(&story_path(&mature).await?)
        .await
        .assert_see("<meta property=\"og:type\" content=\"website\">")
        .assert_dont_see("Not for everyone")
        .assert_dont_see(&format!("{}/share-image.png", mature.slug));
    app.get(format!("/@{}", author.username))
        .await
        .assert_see("<meta property=\"og:type\" content=\"profile\">")
        .assert_see("<meta property=\"og:title\" content=\"Night Owl\">")
        .assert_see("<meta name=\"description\" content=\"I write about leaving the city.\">")
        .assert_see("/share-image.png\">");

    Ok(())
}
