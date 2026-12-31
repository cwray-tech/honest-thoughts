use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel_fortify::RequirePassword;

use crate::http::handlers::{
    authors, comments, feed, follows, mature_content, new_passwords, notifications, password_reset_links, posts,
    profile, publications, reactions, reading_places, reports, security, share_images, story_pages, write,
};
use crate::http::middleware::ensure_user_is_admin::ensure_user_is_admin;

pub fn routes(route: &mut Router) {
    route.get("/", feed::index);
    route.get("/share-image.png", share_images::site);
    route.inertia("/privacy", "legal/Privacy");
    route.inertia("/terms", "legal/Terms");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset-links"));
        route.get("/reset-password/{token}", new_passwords::create);
        route
            .post("/reset-password", new_passwords::store)
            .middleware(Throttle::per_minute(6).bucket("new-passwords"));
    });

    route.middleware(Authenticate).group(|route| {
        route
            .get("/settings/security", security::edit)
            .middleware(RequirePassword);
        route
            .put("/settings/password", security::update)
            .middleware(Throttle::per_minute(6).bucket("password"));
        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route
            .patch("/settings/profile", profile::update)
            .middleware(Throttle::per_minute(10).bucket("profile"));
        route.delete("/settings/profile", profile::destroy);
        route.inertia("/settings/appearance", "settings/Appearance");

        route.get("/mature-content", mature_content::show);
        route.post("/mature-content", mature_content::store);

        route.get("/write", write::index);
        route.post("/write", write::store);
        route.get("/write/{post}/edit", write::edit);
        route
            .patch("/write/{post}", write::update)
            .middleware(Throttle::per_minute(120));
        route.delete("/write/{post}", write::destroy);
        route.post("/write/{post}/publish", publications::store);
        route.delete("/write/{post}/publish", publications::destroy);

        route
            .post("/posts/{post}/comments", comments::store)
            .middleware(Throttle::per_minute(10).bucket("comments"));
        route.delete("/comments/{comment}", comments::destroy);

        route
            .post("/posts/{post}/reports", reports::store_for_story)
            .middleware(Throttle::per_minute(10).bucket("reports"));
        route
            .post("/comments/{comment}/reports", reports::store_for_comment)
            .middleware(Throttle::per_minute(10).bucket("reports"));
        route.prefix("/admin").middleware(ensure_user_is_admin).group(|route| {
            route.get("/reports", reports::index);
            route.patch("/reports/{report}", reports::update);
        });

        route
            .put("/posts/{post}/reaction", reactions::update)
            .middleware(Throttle::per_minute(60).bucket("reactions"));

        route.get("/reading", reading_places::index);
        route
            .put("/posts/{post}/reading-place", reading_places::update)
            .middleware(Throttle::per_minute(60).bucket("reading-places"));
        route.delete("/posts/{post}/reading-place", reading_places::destroy);

        route.get("/notifications", notifications::index);
        route.post("/notifications/read-all", notifications::read_all);
        route.post("/notifications/{notification}/read", notifications::read);

        route.get("/following", follows::index);
        route
            .post("/@{user:username}/follow", follows::store)
            .middleware(Throttle::per_minute(30).bucket("follows"));
        route.delete("/@{user:username}/follow", follows::destroy);
        route
            .put("/@{user:username}/follow/notifications", follows::update_notifications)
            .middleware(Throttle::per_minute(30).bucket("follows"));
    });

    route.get("/.well-known/passkey-endpoints", security::passkey_endpoints);

    route.get("/@{user:username}", authors::show);
    route.get("/@{user:username}/{post:slug}/share-image.png", share_images::show);
    route.get("/@{user:username}/{post:slug}/{page}", story_pages::show);
    route.get("/@{user:username}/{post:slug}", posts::show);

    route.fallback(async || laravel::abort(404));
}
