use laravel::hash::{self, Password};
use laravel::http::middleware::Throttle;
use laravel::http::{IntoResponse, Request, Response};
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel_fortify::{FortifyServiceProvider, LoginRateLimiter, PasskeysServiceProvider};

use crate::actions::fortify::{CreateNewUser, ResetUserPassword};
use crate::models::User;

/// What `AppServiceProvider` in the PHP app requires in production, for password managers.
pub const PASSWORD_RULES: &str = "minlength: 12; required: lower; required: upper; required: digit; required: special;";

/// Fortify with the application's pages, actions, and rate limiters.
pub fn fortify() -> FortifyServiceProvider<User> {
    FortifyServiceProvider::<User>::new()
        .passkeys(PasskeysServiceProvider::new())
        .authenticate_using(|request| {
            let login = laravel_fortify::input::string(request, "login").unwrap_or_default();
            let password = laravel_fortify::input::string(request, "password").unwrap_or_default();

            authenticate(login.trim().to_lowercase(), Password::from(password))
        })
        .create_users_using(CreateNewUser)
        .reset_user_passwords_using(ResetUserPassword)
        .login_view_using(|request| {
            page(
                "auth/Login",
                props! { canResetPassword => true, status => status(request) },
            )
        })
        .register_view_using(|_| page("auth/Register", props! { passwordRules => PASSWORD_RULES }))
        .request_password_reset_link_view_using(|request| {
            page("auth/ForgotPassword", props! { status => status(request) })
        })
        .reset_password_view_using(|request| {
            page(
                "auth/ResetPassword",
                props! {
                    email => laravel_fortify::input::string(request, "email"),
                    token => request.route("token").map(str::to_owned),
                    passwordRules => PASSWORD_RULES,
                },
            )
        })
        .two_factor_challenge_view_using(|_| page("auth/TwoFactorChallenge", props! {}))
        .confirm_password_view_using(|_| page("auth/ConfirmPassword", props! {}))
        .limiter("login", |request| {
            Throttle::per_minute(5).by(LoginRateLimiter::throttle_key(request))
        })
        .limiter("two-factor", |request| {
            let id = request
                .session()
                .ok()
                .and_then(|session| session.get::<serde_json::Value>("login.id"))
                .map(|id| id.to_string())
                .unwrap_or_default();

            Throttle::per_minute(5).by(id)
        })
        .limiter("passkeys", |request| {
            let credential = laravel_fortify::input::string(request, "credential.id");
            let session = request.session().ok().map(|session| session.id().to_owned());
            let network = request.ip_network();

            Throttle::per_minute(10).by(format!("{}|{network}", credential.or(session).unwrap_or_default()))
        })
}

/// Finds the user by email address or username. Usernames never contain an "@".
async fn authenticate(login: String, password: Password) -> laravel::Result<Option<User>> {
    let is_theirs = if login.contains('@') {
        User::email.eq(login)
    } else {
        User::username.eq(login)
    };
    let Some(mut user) = User::query().filter(is_theirs).first().await? else {
        return Ok(None);
    };

    if !hash::check(&password, &user.password).await {
        return Ok(None);
    }

    if hash::needs_rehash(&user.password) {
        update!(user { password: &password }).await?;
    }

    Ok(Some(user))
}

fn page(component: &'static str, props: inertia::Props) -> laravel::Result<Response> {
    Ok(inertia::render(component, props).into_response())
}

fn status(request: &Request) -> Option<String> {
    request.session().ok().and_then(|session| session.get("status"))
}
