use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::share_images;
use crate::config::site::Site;
use crate::http::handlers::share_images as images;
use crate::http::resources::NotificationResource;
use crate::models::{Notification, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let sidebar_state = request.cookie("sidebar_state");
        // What the root view uses for link previews of pages without their own...
        laravel::view::share(
            "site",
            json!({
                "name": laravel::config().app.name,
                "description": laravel::config().section::<Site>().description,
                "url": request.url().to_string(),
                "image": route!(images::site)?.to_string(),
                "image_width": share_images::WIDTH,
                "image_height": share_images::HEIGHT,
            }),
        );

        let reader = user.clone();
        let menu_reader = user.clone();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            "notifications.unread_count" => inertia::lazy(async move || unread_count(reader.as_ref()).await),
            // Fetched when the reader opens the bell menu...
            "notifications.recent" => inertia::optional(async move || recent(menu_reader.as_ref()).await),
            sidebarOpen => sidebar_state.is_none_or(|state| state == "true"),
        })
    }
}

async fn unread_count(reader: Option<&User>) -> laravel::Result<u64> {
    let Some(reader) = reader else {
        return Ok(0);
    };

    Notification::query()
        .filter(Notification::is_for(reader) & Notification::is_unread())
        .count()
        .await
}

async fn recent(reader: Option<&User>) -> laravel::Result<Vec<NotificationResource>> {
    let Some(reader) = reader else {
        return Ok(Vec::new());
    };
    let notifications = Notification::query()
        .filter(Notification::is_for(reader))
        .order_by(Notification::created_at.desc())
        .order_by(Notification::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(notifications.into_iter().map(NotificationResource::from).collect())
}
