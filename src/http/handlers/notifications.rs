use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::notifications;
use crate::http::resources::NotificationResource;
use crate::models::{Notification, User};

/// The reader's notifications, newest first.
pub async fn index(Authenticated(reader): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Notifications",
        props! {
            inbox => inertia::scroll_with(async move || {
                let inbox = Notification::query()
                    .filter(Notification::is_for(&reader))
                    .order_by(Notification::created_at.desc())
                    .order_by(Notification::id.desc())
                    .paginate(20)
                    .await?;

                Ok::<_, laravel::Error>(inbox.map(NotificationResource::from))
            }),
        },
    ))
}

/// Marks a notification as read and opens the story it is about.
pub async fn read(
    Authenticated(reader): Authenticated<User>,
    mut notification: Notification,
) -> laravel::Result<Redirect> {
    let is_theirs = notification.notifiable_type == Notification::USER && notification.notifiable_id == reader.id;
    laravel::abort_if(!is_theirs, 404)?;

    notifications::mark_read(&mut notification).await?;
    let story = &notification.data;

    Ok(Redirect::to(format!("/@{}/{}", story.author.username, story.slug)))
}

pub async fn read_all(Authenticated(reader): Authenticated<User>) -> laravel::Result<Redirect> {
    notifications::mark_all_read(&reader).await?;

    Ok(Redirect::back())
}
