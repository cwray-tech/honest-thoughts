use app::actions::story_pages::page_starts;
use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn paragraph(words: usize) -> Value {
    text_block("paragraph", &vec!["word"; words].join(" "))
}

fn heading() -> Value {
    text_block("heading", "Chapter")
}

fn text_block(r#type: &str, text: &str) -> Value {
    json!({ "type": r#type, "content": [{ "type": "text", "text": text }] })
}

fn paragraphs(count: usize, words: usize) -> Vec<Value> {
    vec![paragraph(words); count]
}

/// Three pages, which start with "Opening", "Middle" and "Ending".
fn three_page_story() -> Value {
    let blocks = ["Opening", "Middle", "Ending"].map(|name| [text_block("paragraph", name), paragraph(1_499)]);

    json!({ "type": "doc", "content": blocks.concat() })
}

async fn url(post: &Post) -> laravel::Result<String> {
    let author = User::find_or_fail(post.user_id).await?;

    Ok(format!("/@{}/{}", author.username, post.slug))
}

#[test]
fn short_stories_stay_on_one_page() {
    assert_eq!(page_starts(&[]), [0]);
    assert_eq!(page_starts(&paragraphs(10, 100)), [0]);
    // A second page would have fewer than 400 words...
    assert_eq!(page_starts(&paragraphs(18, 100)), [0]);
}

#[test]
fn long_stories_split_between_blocks_near_the_target_length() {
    assert_eq!(page_starts(&paragraphs(19, 100)), [0, 15]);
    assert_eq!(page_starts(&paragraphs(48, 100)), [0, 15, 30]);
}

#[test]
fn pages_prefer_to_start_at_a_nearby_heading() {
    for at in [11, 18] {
        let mut blocks = paragraphs(40, 100);
        blocks.insert(at, heading());

        assert_eq!(page_starts(&blocks)[1], at);
    }

    let mut blocks = paragraphs(40, 100);
    blocks.insert(5, heading());
    assert_eq!(page_starts(&blocks)[1], 16);
}

#[test]
fn a_heading_is_never_left_at_the_bottom_of_a_page() {
    let mut blocks = paragraphs(14, 100);
    blocks.push(heading());
    blocks.push(text_block("heading", "Smaller heading"));
    blocks.extend(paragraphs(15, 100));

    assert_eq!(page_starts(&blocks), [0, 14]);
}

#[test]
fn a_block_is_never_split_and_leaves_no_tiny_page_around_it() {
    assert_eq!(page_starts(&[paragraph(5_000)]), [0]);
    assert_eq!(page_starts(&[paragraph(10), paragraph(5_000), paragraph(10)]), [0]);
    assert_eq!(page_starts(&[paragraph(5_000), paragraph(5_000)]), [0, 1]);
}

#[test]
fn a_divider_stays_at_the_end_of_the_page_before_it() {
    let mut blocks = paragraphs(30, 100);
    blocks.insert(15, json!({ "type": "horizontalRule" }));

    assert_eq!(page_starts(&blocks), [0, 16]);
}

#[test]
fn stories_in_every_language_are_split() {
    let cyrillic = text_block("paragraph", &vec!["слово"; 1_500].join(" "));
    let japanese = text_block("paragraph", &"物語".repeat(1_500));

    assert_eq!(page_starts(&[cyrillic.clone(), cyrillic]), [0, 1]);
    assert_eq!(page_starts(&[japanese.clone(), japanese]), [0, 1]);
}

#[laravel::test]
async fn each_page_has_its_own_address_text_and_link_preview(app: Application) -> laravel::Result<()> {
    let post =
        create!(Post::factory() { title: "My book", body: three_page_story(), body_html: "whole story" }).await?;
    let url = url(&post).await?;

    for (page, address, title, shown, others) in [
        (1, url.clone(), "My book", "Opening", ["Middle", "Ending"]),
        (
            2,
            format!("{url}/2"),
            "My book (page 2 of 3)",
            "Middle",
            ["Opening", "Ending"],
        ),
        (
            3,
            format!("{url}/3"),
            "My book (page 3 of 3)",
            "Ending",
            ["Opening", "Middle"],
        ),
    ] {
        let response = app.get(&address).await;
        response
            .assert_ok()
            .assert_see(shown)
            .assert_dont_see(others[0])
            .assert_dont_see(others[1])
            .assert_dont_see("whole story")
            .assert_see(&format!(r#"<meta property="og:title" content="{title}">"#))
            .assert_see(&format!("{title} - Unsign</title>"));
        let html = response.text().to_owned();
        let canonical = html
            .split(r#"<link rel="canonical" href=""#)
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .unwrap_or_default();

        assert!(canonical.ends_with(&address), "{canonical} should end with {address}");
        response
            .assert_inertia()
            .component("posts/Show")
            .equals("post.page", page)
            .equals("post.pages_count", 3);
    }

    Ok(())
}

#[laravel::test]
async fn pages_that_do_not_exist_respond_with_404(app: Application) -> laravel::Result<()> {
    let long = create!(Post::factory() { body: three_page_story() }).await?;
    let short = Post::factory().create().await?;

    for page in ["0", "1", "4", "-1", "two", "99999999999999999999999"] {
        app.get(format!("{}/{page}", url(&long).await?))
            .await
            .assert_not_found();
    }
    app.get(format!("{}/2", url(&short).await?)).await.assert_not_found();
    app.get(format!("{}/2/3", url(&long).await?)).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn readers_already_in_a_shortened_story_move_to_its_last_page(app: Application) -> laravel::Result<()> {
    let long = create!(Post::factory() { body: three_page_story() }).await?;
    let short = Post::factory().create().await?;
    let draft = create!(Post::factory().draft() { body: three_page_story() }).await?;

    let page = app.get(url(&long).await?).await.assert_inertia();
    let version = page.page().version.clone();

    for (post, last_page) in [(&long, "/3"), (&short, "")] {
        let url = url(post).await?;

        app.get(format!("{url}/9"))
            .header("X-Inertia", "true")
            .header("X-Inertia-Version", &version)
            .await
            .assert_redirect_to(format!("{url}{last_page}"));
    }
    app.get(format!("{}/9", url(&draft).await?))
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_page_opens_only_under_its_own_author_and_beside_the_share_image(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() { body: three_page_story() }).await?;
    let other = User::factory().create().await?;

    app.get(format!("/@{}/{}/2", other.username, post.slug))
        .await
        .assert_not_found();
    app.get(format!("{}/share-image.png", url(&post).await?))
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");

    Ok(())
}

#[laravel::test]
async fn a_story_without_a_document_shows_its_saved_html(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() { body_html: "<p>Saved html</p>" }).await?;

    app.get(url(&post).await?)
        .await
        .assert_inertia()
        .equals("post.body_html", "<p>Saved html</p>")
        .equals("post.pages_count", 1)
        .has("comments")
        .has("reactions");

    Ok(())
}

#[laravel::test]
async fn readers_respond_on_the_last_page(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory() { body: three_page_story() }).await?;
    let url = url(&post).await?;

    for address in [url.clone(), format!("{url}/2")] {
        app.get(address)
            .await
            .assert_inertia()
            .equals("commentsCount", 0)
            .missing("comments")
            .missing("reactions");
    }
    app.get(format!("{url}/3"))
        .await
        .assert_inertia()
        .has("comments")
        .has("reactions");

    Ok(())
}

#[laravel::test]
async fn only_the_author_can_open_the_pages_of_a_draft(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let draft = create!(Post::factory().draft() { author: &author, body: three_page_story() }).await?;
    let page = format!("{}/2", url(&draft).await?);

    app.get(&page).await.assert_not_found();
    app.get(&page).acting_as(&reader).await.assert_not_found();
    app.get(&page).acting_as(&author).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn every_page_of_a_mature_story_is_gated(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().mature() { title: "Secret title", body: three_page_story() }).await?;
    let opted_in = User::factory().viewing_mature_content().create().await?;
    let url = url(&post).await?;

    // The gate doesn't say which pages exist...
    for page in [2, 3, 9] {
        app.get(format!("{url}/{page}"))
            .await
            .assert_dont_see("Secret title")
            .assert_dont_see("Middle")
            .assert_dont_see("Ending")
            .assert_inertia()
            .component("posts/MatureGate");
    }
    app.get(format!("{url}/2"))
        .acting_as(&opted_in)
        .await
        .assert_inertia()
        .component("posts/Show");

    Ok(())
}

#[laravel::test]
async fn the_editor_learns_where_pages_start(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = create!(Post::factory().draft() { author: &author }).await?;

    app.patch(format!("/write/{}", post.id))
        .acting_as(&author)
        .json(json!({ "body": three_page_story() }))
        .await
        .assert_ok()
        .assert_json_path("page_starts", json!([0, 2, 4]));
    app.get(format!("/write/{}/edit", post.id))
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("pageStarts", json!([0, 2, 4]));

    Ok(())
}
