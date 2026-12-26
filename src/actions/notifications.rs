use laravel::db;
use laravel::model::{row, update};
use laravel::prelude::*;
use laravel::stream::TryStreamExt;

use crate::models::{Follow, Notification, Post, StoryPublished, User};

/// Puts a new story in the readers' inboxes.
pub async fn announce(story: &StoryPublished, reader_ids: impl IntoIterator<Item = i64>) -> laravel::Result<()> {
    let rows: Vec<_> = reader_ids
        .into_iter()
        .map(|reader_id| {
            row!(Notification {
                r#type: Notification::STORY_PUBLISHED,
                notifiable_type: Notification::USER,
                notifiable_id: reader_id,
                data: story,
            })
        })
        .collect();

    if !rows.is_empty() {
        Notification::insert(rows).await?;
    }

    Ok(())
}

/// Marks a notification as read, keeping the time it was first read.
pub async fn mark_read(notification: &mut Notification) -> laravel::Result<()> {
    if notification.read_at.is_some() {
        return Ok(());
    }

    update!(notification {
        read_at: laravel::now()
    })
    .await
}

pub async fn mark_all_read(reader: &User) -> laravel::Result<()> {
    update!(Notification::query().filter(Notification::is_for(reader) & Notification::is_unread()) {
        read_at: laravel::now()
    })
    .await?;

    Ok(())
}

/// Notifies every follower who asked to hear when this author publishes.
pub async fn announce_to_followers(post: &Post) -> laravel::Result<()> {
    // The author may have withdrawn the story while the job was waiting...
    if !post.is_published() || post.deleted_at.is_some() {
        return Ok(());
    }

    let author = User::find_or_fail(post.user_id).await?;
    let story = StoryPublished::new(post, &author);
    let mut subscribers = Follow::author_id.eq(author.id) & Follow::notify.eq(true);

    if post.is_mature {
        subscribers &= Follow::follower.exists_where(User::mature_content_confirmed_at.is_not_null());
    }

    // All or nothing, so that a retry never notifies the same reader twice...
    db::transaction(async |_tx| {
        let mut pages = Follow::query().filter(subscribers).chunk_by_id(500);

        while let Some(follows) = pages.try_next().await? {
            announce(&story, follows.iter().map(|follow| follow.follower_id)).await?;
        }

        Ok(())
    })
    .await
}
