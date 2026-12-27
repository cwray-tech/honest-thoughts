//! Runs the app on a database that the PHP app migrated and seeded, with the same `APP_KEY`.
//!
//! Each test gets a copy of the SQLite fixture. To try another database that `generate.php`'s data was
//! loaded into, set `PHP_APP_DATABASE_URL`. The tests change it, so use a throwaway one, load it
//! afresh for every run, and pass `--test-threads=1`.

use std::env;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Notification, Post, User};
use app::services::email_hash;
use laravel::Application;
use laravel::db;
use laravel::testing::prelude::*;
use laravel_fortify::TwoFactorAuthenticationProvider;

/// The key and secret `tests/fixtures/generate.php` used. They protect nothing.
const APP_KEY: &str = "base64:cHJvdG90eXBlLW9ubHkta2V5LW5vdC1hLXNlY3JldCE=";
const TWO_FACTOR_SECRET: &str = "JBSWY3DPEHPK3PXP";

fn copy_of_fixture() -> String {
    static COPIES: AtomicU32 = AtomicU32::new(0);

    let copy = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("php-app-{}.sqlite", COPIES.fetch_add(1, Ordering::Relaxed)));
    // An earlier run's unfinished writes would be replayed into the new copy...
    for leftover in ["sqlite-wal", "sqlite-shm"] {
        let _ = fs::remove_file(copy.with_extension(leftover));
    }
    fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/php-app.sqlite"),
        &copy,
    )
    .expect("the fixture can be copied");

    format!("sqlite://{}?mode=rw", copy.display().to_string().replace('\\', "/"))
}

fn php_app() -> Application {
    let url = env::var("PHP_APP_DATABASE_URL").unwrap_or_else(|_| copy_of_fixture());
    let connection = if url.starts_with("sqlite") { "sqlite" } else { "mysql" };

    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_KEY", APP_KEY),
            ("EMAIL_HASH_KEY", "testing-only-key-that-protects-nothing"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", connection),
            ("DATABASE_URL", url.as_str()),
            ("MAIL_MAILER", "log"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        .create()
}

/// The PHP migrations that did the same work under other names.
const DONE_IN_PHP: [&str; 11] = [
    "0001_01_01_000001_create_sessions_table",
    "2014_10_12_200000_add_two_factor_columns_to_users_table",
    "0001_01_01_000002_create_cache_table",
    "0001_01_01_000003_create_jobs_table",
    "2026_12_26_000000_add_pen_name_columns_to_users_table",
    "2026_12_26_000001_create_posts_table",
    "2026_12_26_000002_create_comments_table",
    "2026_12_26_000003_create_reactions_table",
    "2026_12_26_000004_create_follows_table",
    "2026_12_26_000005_create_notifications_table",
    "2026_12_26_000006_create_reports_table",
];

/// Runs the migrations that the app gained since it left PHP.
async fn migrate(app: &Application) -> laravel::Result<()> {
    for migration in DONE_IN_PHP {
        db::query!("INSERT INTO migrations (migration, batch) VALUES ({migration}, 1)")
            .insert()
            .await?;
    }
    app.command("migrate --force").await.assert_successful();

    Ok(())
}

async fn user(username: &str) -> laravel::Result<User> {
    User::query().filter(User::username.eq(username)).first_or_fail().await
}

#[laravel::test(app = php_app)]
async fn the_feed_shows_the_php_apps_published_stories(app: Application) -> laravel::Result<()> {
    migrate(&app).await?;

    app.get("/")
        .acting_as(&user("quietfox").await?)
        .await
        .assert_ok()
        .assert_dont_see("Deleted story")
        .assert_dont_see("Hidden story")
        .assert_dont_see("Mature story")
        .assert_dont_see("Draft story")
        .assert_inertia()
        .component("Feed")
        .equals("posts.data.0.title", "Discussed story")
        .equals("posts.data.0.comments_count", 2);

    Ok(())
}

#[laravel::test(app = php_app)]
async fn every_php_story_opens_or_is_refused_as_in_php(app: Application) -> laravel::Result<()> {
    migrate(&app).await?;

    for post in Post::query().with(Post::author).get().await? {
        let response = app.get(format!("/@{}/{}", post.author.username, post.slug)).await;

        if post.deleted_at.is_some() || !post.is_published() {
            response.assert_not_found();
        } else {
            let component = if post.is_mature {
                "posts/MatureGate"
            } else {
                "posts/Show"
            };
            response.assert_ok().assert_inertia().component(component);
        }
    }

    Ok(())
}

#[laravel::test(app = php_app)]
async fn removed_php_comments_stay_only_with_visible_replies(app: Application) -> laravel::Result<()> {
    migrate(&app).await?;

    app.get("/@quietfox/discussed-story")
        .await
        .assert_dont_see("Deleted with a reply")
        .assert_inertia()
        .has_count("comments.data", 2)
        .equals("comments.data.0.body", "Visible thread")
        .equals("comments.data.1.is_removed", true)
        .has_count("comments.data.1.replies", 1);

    Ok(())
}

#[laravel::test(app = php_app)]
async fn migrating_leaves_no_email_address_behind(app: Application) -> laravel::Result<()> {
    migrate(&app).await?;

    let fox = user("quietfox").await?;
    assert_eq!(fox.email_hash, email_hash::make("test@example.com").await?);
    assert!(db::query!("SELECT email FROM users").select().await.is_err());
    assert!(
        db::query!("SELECT email FROM password_reset_tokens")
            .select()
            .await
            .is_err()
    );

    Ok(())
}

#[laravel::test(app = php_app)]
async fn a_php_password_logs_in(app: Application) -> laravel::Result<()> {
    migrate(&app).await?;

    app.post("/login")
        .form([("login", "test@example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/write")
        .assert_authenticated_as(&user("quietfox").await?);

    app.post("/login")
        .form([("login", "test@example.com"), ("password", "wrong")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test(app = php_app)]
async fn a_php_two_factor_secret_is_still_required_and_accepted(app: Application) -> laravel::Result<()> {
    migrate(&app).await?;

    let credentials = [("login", "admin@example.com"), ("password", "password")];
    let challenged = app.post("/login").form(credentials).await;
    challenged.assert_redirect_to("/two-factor-challenge").assert_guest();

    app.post("/two-factor-challenge")
        .with_cookies_from(&challenged)
        .form([("code", "000000")])
        .await
        .assert_guest();

    let code =
        TwoFactorAuthenticationProvider::code_at(TWO_FACTOR_SECRET, TwoFactorAuthenticationProvider::timestamp())
            .expect("the secret is valid");
    let challenged = app.post("/login").form(credentials).await;

    app.post("/two-factor-challenge")
        .with_cookies_from(&challenged)
        .form([("code", code.as_str())])
        .await
        .assert_authenticated_as(&user("moderator").await?);

    Ok(())
}

#[laravel::test(app = php_app)]
async fn a_php_recovery_code_works_once(app: Application) -> laravel::Result<()> {
    migrate(&app).await?;

    let credentials = [("login", "admin@example.com"), ("password", "password")];
    let recovery = [("recovery_code", "recovery-code-one")];

    let challenged = app.post("/login").form(credentials).await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&challenged)
        .form(recovery)
        .await
        .assert_authenticated_as(&user("moderator").await?);

    let challenged = app.post("/login").form(credentials).await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&challenged)
        .form(recovery)
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test(app = php_app)]
async fn php_notifications_can_be_read_and_opened(app: Application) -> laravel::Result<()> {
    migrate(&app).await?;

    let notification = Notification::query()
        .filter(Notification::is_unread())
        .order_by(Notification::id)
        .first_or_fail()
        .await?;
    let reader = User::find_or_fail(notification.notifiable_id).await?;

    app.get("/notifications")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .has("inbox.data.0.data.title");
    app.post(format!("/notifications/{}/read", notification.id))
        .acting_as(&reader)
        .await
        .assert_redirect();
    assert!(Notification::find_or_fail(notification.id).await?.read_at.is_some());

    Ok(())
}
