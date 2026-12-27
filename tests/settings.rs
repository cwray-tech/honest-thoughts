use app::models::{Post, User};
use app::services::email_hash;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

const NEW_PASSWORD: &str = "Correct-horse-42";

async fn fresh(user: &User) -> laravel::Result<User> {
    User::find_or_fail(user.id).await
}

fn password_change(current: &'static str, new: &'static str) -> [(&'static str, &'static str); 3] {
    [
        ("current_password", current),
        ("password", new),
        ("password_confirmation", new),
    ]
}

#[laravel::test]
async fn settings_pages_need_a_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (path, component) in [
        ("/settings/profile", "settings/Profile"),
        ("/settings/appearance", "settings/Appearance"),
    ] {
        app.get(path).await.assert_redirect_to("/login");
        app.get(path)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }
    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/profile");
    app.patch("/settings/profile").await.assert_redirect_to("/login");
    app.put("/settings/password").await.assert_redirect_to("/login");
    app.delete("/settings/profile").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_profile_can_be_updated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", "Night Owl"),
            ("username", " NightOwl_42 "),
            ("bio", "Writes after midnight."),
            ("email", "Owl@Example.com"),
            ("current_password", "password"),
        ])
        .await
        .assert_redirect_to("/settings/profile");

    let updated = fresh(&user).await?;
    assert_eq!(updated.name, "Night Owl");
    assert_eq!(updated.username, "nightowl_42");
    assert_eq!(updated.bio.as_deref(), Some("Writes after midnight."));
    assert_eq!(updated.email_hash, email_hash::make("owl@example.com").await?);

    // The new address works for logging in, however it is typed...
    app.post("/login")
        .form([("login", "Owl@Example.com"), ("password", "password")])
        .await
        .assert_authenticated_as(&updated);

    // Leaving the address empty keeps it...
    app.patch("/settings/profile")
        .acting_as(&updated)
        .form([
            ("name", "Night Owl"),
            ("username", "nightowl_42"),
            ("bio", "Writes after midnight."),
            ("email", ""),
        ])
        .await
        .assert_redirect_to("/settings/profile");
    assert_eq!(fresh(&user).await?.email_hash, updated.email_hash);

    // Saving without changes is fine, and an emptied bio is removed...
    app.patch("/settings/profile")
        .acting_as(&updated)
        .form([
            ("name", "Night Owl"),
            ("username", "nightowl_42"),
            ("bio", ""),
            ("email", "owl@example.com"),
            ("current_password", "password"),
        ])
        .await
        .assert_redirect_to("/settings/profile");
    let saved = fresh(&user).await?;
    assert_eq!(saved.bio, None);
    assert_eq!(saved.email_hash, updated.email_hash);
    assert!(saved.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_new_email_needs_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let update = |password: &'static str| {
        app.patch("/settings/profile")
            .acting_as(&user)
            .from("/settings/profile")
            .form([
                ("name", "Night Owl"),
                ("username", "night_owl"),
                ("email", "thief@example.com"),
                ("current_password", password),
            ])
    };

    for password in ["", "wrong-password"] {
        update(password)
            .await
            .assert_redirect_back_with_errors(&["current_password"]);
    }
    assert_eq!(fresh(&user).await?.email_hash, user.email_hash);

    Ok(())
}

#[laravel::test]
async fn a_username_and_email_must_be_valid_and_free(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(User::factory() { username: "taken", email_hash: email_hash::make("taken@example.com").await? }).await?;
    let update = |username: &'static str, email: &'static str| {
        app.patch("/settings/profile")
            .acting_as(&user)
            .json(json!({ "name": "Night Owl", "username": username, "email": email, "current_password": "password" }))
    };

    update("Taken", "Taken@Example.com")
        .await
        .assert_invalid(&["email"])
        .assert_invalid_messages(&[("username", "The username has already been taken.")]);
    update("night owl", "owl@example.com").await.assert_invalid_messages(&[(
        "username",
        "Usernames may only contain lowercase letters, numbers and underscores.",
    )]);
    update("ab", "not-an-address")
        .await
        .assert_invalid(&["username", "email"]);
    assert_eq!(fresh(&user).await?.username, user.username);

    Ok(())
}

#[laravel::test]
async fn the_password_can_be_changed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let login = |password: &'static str| {
        app.post("/login")
            .form([("login", user.username.clone()), ("password", password.to_owned())])
    };
    let here = login("password").await;
    let elsewhere = login("password").await;

    let changed = app
        .put("/settings/password")
        .with_cookies_from(&here)
        .from("/settings/security")
        .form(password_change("password", NEW_PASSWORD))
        .await;
    changed.assert_redirect_to("/settings/security");

    // This browser stays logged in and the others don't...
    app.get("/settings/profile")
        .with_cookies_from(&changed)
        .await
        .assert_ok();
    app.get("/settings/profile")
        .with_cookies_from(&elsewhere)
        .await
        .assert_redirect_to("/login");
    login("password").await.assert_guest();
    login(NEW_PASSWORD).await.assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_password_change_needs_the_current_and_a_strong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (input, field) in [
        (password_change("wrong-password", NEW_PASSWORD), "current_password"),
        (password_change("password", "weak"), "password"),
    ] {
        app.put("/settings/password")
            .acting_as(&user)
            .from("/settings/security")
            .form(input)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }
    app.post("/login")
        .form([("login", user.username.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_needs_its_password_and_removes_its_stories(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = Post::factory().create().await?;
    create!(Post::factory() { author: &user }).await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .from("/settings/profile")
        .form([("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["password"]);
    assert_eq!(User::query().filter(User::id.eq(user.id)).count().await?, 1);

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    assert_eq!(User::query().filter(User::id.eq(user.id)).count().await?, 0);
    let stories = Post::query().get().await?;
    assert_eq!(stories.iter().map(|post| post.id).collect::<Vec<_>>(), [other.id]);

    Ok(())
}

#[laravel::test]
async fn password_managers_can_find_the_passkey_settings(app: Application) {
    let response = app.get("/.well-known/passkey-endpoints").await;
    let body: serde_json::Value = response.json();

    for key in ["enroll", "manage"] {
        assert!(
            body[key]
                .as_str()
                .is_some_and(|url| url.ends_with("/settings/security"))
        );
    }
}
