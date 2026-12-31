use app::models::User;
use app::services::email_hash;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

const NEW_PASSWORD: &str = "Correct-horse-42";

async fn owl() -> laravel::Result<User> {
    create!(User::factory() {
        username: "night_owl",
        email_hash: email_hash::make("owl@example.com").await?,
    })
    .await
}

#[laravel::test]
async fn a_forgotten_password_is_reset_through_the_address_that_was_typed(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = owl().await?;

    app.post("/forgot-password")
        .form([("email", "Owl@Example.com")])
        .await
        .assert_redirect();

    mail.assert_queued_where::<ResetPasswordEmail>(|email| email.has_to("owl@example.com"));
    let emails = mail.queued::<ResetPasswordEmail>();
    let email = emails[0].mailable();
    assert!(!email.url.contains("example.com"), "{}", email.url);

    app.get(email.url.as_str())
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("token", email.token.as_str())
        .equals("username", "night_owl");

    app.post("/reset-password")
        .form([
            ("token", email.token.as_str()),
            ("username", "night_owl"),
            ("password", NEW_PASSWORD),
            ("password_confirmation", NEW_PASSWORD),
        ])
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .form([("login", "owl@example.com"), ("password", NEW_PASSWORD)])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_unknown_address_gets_no_mail_and_the_same_answer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect()
        .assert_session_has(
            "status",
            "If that address has an account, we've emailed it a reset link.",
        );
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_wrong_token_or_username_resets_nothing(app: Application) -> laravel::Result<()> {
    let user = owl().await?;

    for username in ["night_owl", "nobody"] {
        app.post("/reset-password")
            .form([
                ("token", "wrong"),
                ("username", username),
                ("password", NEW_PASSWORD),
                ("password_confirmation", NEW_PASSWORD),
            ])
            .await
            .assert_invalid(&["email"]);
    }
    app.post("/login")
        .form([("login", user.username.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
