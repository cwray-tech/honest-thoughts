use app::models::User;
use app::services::email_hash;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_visitor_can_register(app: Application) -> laravel::Result<()> {
    let password = "Correct-horse-42";

    app.post("/register")
        .form([
            ("name", "New Writer"),
            ("username", "New_Writer"),
            ("email", "Writer@Example.com"),
            ("password", password),
            ("password_confirmation", password),
        ])
        .await
        .assert_redirect_to("/write")
        .assert_authenticated();

    let writer = User::query()
        .filter(User::username.eq("new_writer"))
        .first_or_fail()
        .await?;
    assert_eq!(writer.email_hash, email_hash::make("writer@example.com").await?);
    assert!(!format!("{writer:?}").to_lowercase().contains("writer@example.com"));

    Ok(())
}

#[laravel::test]
async fn a_weak_password_is_refused(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "New Writer"),
            ("username", "writer"),
            ("email", "writer@example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();
}

#[laravel::test]
async fn an_email_or_a_username_logs_in_however_it_is_typed(app: Application) -> laravel::Result<()> {
    let user =
        create!(User::factory() { username: "night_owl", email_hash: email_hash::make("owl@example.com").await? })
            .await?;

    for login in ["owl@example.com", " OWL@Example.com ", "night_owl", "Night_Owl"] {
        app.post("/login")
            .form([("login", login), ("password", "password")])
            .await
            .assert_redirect_to("/write")
            .assert_authenticated_as(&user);
    }

    Ok(())
}

#[laravel::test]
async fn a_wrong_login_is_refused_and_a_sixth_try_must_wait(app: Application) -> laravel::Result<()> {
    create!(User::factory() { username: "night_owl" }).await?;

    app.post("/login")
        .form([("login", "nobody"), ("password", "password")])
        .await
        .assert_invalid(&["login"])
        .assert_guest();

    for _ in 0..5 {
        app.post("/login")
            .form([("login", "night_owl"), ("password", "wrong")])
            .await
            .assert_guest();
    }
    app.post("/login")
        .form([("login", "Night_Owl"), ("password", "password")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn security_settings_need_a_login_and_a_recent_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security").await.assert_redirect_to("/login");
    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.get("/user/passkeys/options").await.assert_redirect_to("/login");

    let confirmed = app
        .post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "password")])
        .await;
    app.get("/settings/security")
        .acting_as(&user)
        .with_cookies_from(&confirmed)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Security")
        .equals("canManagePasskeys", true)
        .equals("canManageTwoFactor", true)
        .has_count("passkeys", 0);

    app.get("/user/passkeys/options")
        .acting_as(&user)
        .with_cookies_from(&confirmed)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_passkey_login_goes_to_the_writers_stories(_app: Application) {
    assert_eq!(
        laravel::config().section::<laravel_passkey::PasskeysConfig>().redirect,
        "/write"
    );
}
