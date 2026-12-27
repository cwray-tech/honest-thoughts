use std::sync::Arc;

use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TrimStrings;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};
use laravel_fortify::{Feature, FortifyConfig, PasskeyOptions, TwoFactorOptions};
use laravel_passkey::PasskeysConfig;

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::services::moderation::{ContentModerator, NullModerator};
use crate::{providers, routes};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            let fortify = config.section_mut::<FortifyConfig>();
            fortify.home = "/write".to_owned();
            // An email address or a username...
            fortify.username = "login".to_owned();
            fortify.lowercase_usernames = true;
            fortify.limiters.login = Some("login".to_owned());
            fortify.limiters.two_factor = Some("two-factor".to_owned());
            fortify.features = vec![
                Feature::Registration,
                Feature::TwoFactorAuthentication(TwoFactorOptions::new().confirm(true).confirm_password(true)),
                Feature::Passkeys(PasskeyOptions {
                    confirm_password: Some(true),
                }),
            ];

            // Fortify copied its default home here before this closure changed it...
            config.section_mut::<PasskeysConfig>().redirect = "/write".to_owned();
        })
        .with_errors(|errors, _| {
            // Old input waits in the session, which is stored...
            errors.dont_flash(["email", "login"]);
        })
        .with_providers(|list| {
            list.add(providers::fortify());
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(12).letters().mixed_case().numbers().symbols());
            app.singleton_as(async |_| Ok(Arc::new(NullModerator) as Arc<dyn ContentModerator>));
        })
        .with_auth(|auth, config| {
            auth.session::<model::Users<User>>();
            laravel_fortify::pages::<User>(auth, config);
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            // Spaces around bold or linked words are part of the story...
            middleware.replace(TrimStrings::except(["body.*"]));
            middleware.replace(EncryptCookies::except(["appearance", "sidebar_state"]));
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
