use std::collections::HashMap;

use laravel::db::seeder;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::actions::{comments, notifications, posts, reactions, stories};
use crate::models::{Comment, Follow, Post, PostStatus, ReactionType, User};
use crate::services::email_hash;

#[derive(Deserialize)]
struct Pen {
    name: String,
    username: String,
    bio: String,
    stories: Vec<Story>,
}

#[derive(Deserialize)]
struct Story {
    title: String,
    /// `None` for a draft.
    days_ago: Option<i64>,
    /// Lines that start with "## " are headings, all others paragraphs.
    body: Vec<String>,
    #[serde(default)]
    comments: Vec<Thread>,
}

#[derive(Deserialize)]
struct Thread {
    by: String,
    body: String,
    #[serde(default)]
    replies: Vec<Thread>,
}

/// Hand-written stories, pen names, comments, and reactions, so that a fresh install has something
/// worth reading. Safe to run more than once.
#[seeder(without_events)]
pub async fn starter_content() -> laravel::Result<()> {
    let pens: Vec<Pen> = serde_json::from_str(include_str!("data/starter-stories.json"))?;
    let mut users = Vec::new();

    for pen in &pens {
        users.push(find_or_create_user(pen).await?);
    }

    let by_username: HashMap<_, _> = users.iter().map(|user| (user.username.as_str(), user)).collect();
    let mut latest: Vec<Post> = Vec::new();

    for (pen, author) in pens.iter().zip(&users) {
        let mut newest: Option<Post> = None;

        for (index, story) in pen.stories.iter().enumerate() {
            let Some(post) = add_story(author, story, index).await? else {
                continue;
            };
            let Some(published_at) = post.published_at else {
                continue;
            };

            add_comments(&post, published_at, &story.comments, &by_username).await?;
            add_reactions(&post, &users).await?;

            if newest
                .as_ref()
                .is_none_or(|newest| newest.published_at < post.published_at)
            {
                newest = Some(post);
            }
        }
        latest.extend(newest);
    }

    add_follows(&users).await?;

    for post in latest {
        notifications::announce_to_followers(&post).await?;
    }

    Ok(())
}

/// New accounts get a random password, so nobody can log in to them.
async fn find_or_create_user(pen: &Pen) -> laravel::Result<User> {
    User::first_or_create(
        User::username.eq(&pen.username),
        create!(User {
            name: &pen.name,
            bio: &pen.bio,
            email_hash: email_hash::make(&format!("{}@example.com", pen.username)).await?,
            email_verified_at: laravel::now(),
            password: str::password(32),
            ..
        }),
    )
    .await
}

/// Adds a story unless its author already has one with this title, even a deleted one.
async fn add_story(author: &User, story: &Story, index: usize) -> laravel::Result<Option<Post>> {
    let is_known = Post::query()
        .filter(Post::user_id.eq(author.id) & Post::title.eq(&story.title))
        .exists()
        .await?;

    if is_known {
        return Ok(None);
    }

    let body = document(&story.body);
    let rendered = stories::render(Some(&body));
    let now = laravel::now().timestamp();
    let published_at = story
        .days_ago
        .map(|days| now - (days * 24).hours() - spread(author.id, index, 600).minutes());

    let mut post = create!(Post {
        author: author,
        title: &story.title,
        slug: posts::generate_slug(&story.title),
        body: body,
        body_html: rendered.html,
        excerpt: rendered.excerpt,
        reading_time_minutes: rendered.reading_time_minutes,
        comments_enabled: true,
        status: match published_at {
            Some(_) => PostStatus::Published,
            None => PostStatus::Draft,
        },
        published_at: published_at,
    })
    .await?;

    let written_at = published_at.unwrap_or(now);
    update!(post {
        created_at: written_at,
        updated_at: written_at
    })
    .await?;

    Ok(Some(post))
}

fn document(lines: &[String]) -> Value {
    let blocks: Vec<_> = lines
        .iter()
        .map(|line| match line.strip_prefix("## ") {
            Some(heading) => json!({
                "type": "heading",
                "attrs": { "level": 2 },
                "content": [{ "type": "text", "text": heading }],
            }),
            None => json!({ "type": "paragraph", "content": [{ "type": "text", "text": line }] }),
        })
        .collect();

    json!({ "type": "doc", "content": blocks })
}

/// Adds the story's threads, spaced out after it was published so that they read in order.
async fn add_comments(
    post: &Post,
    published_at: Timestamp,
    threads: &[Thread],
    users: &HashMap<&str, &User>,
) -> laravel::Result<()> {
    let mut posted_at = published_at;

    for (index, thread) in threads.iter().enumerate() {
        posted_at += (20 + spread(post.id, index, 280)).minutes();
        let root = add_comment(post, thread, posted_at, users, None).await?;

        for (index, reply) in thread.replies.iter().enumerate() {
            posted_at += (10 + spread(root.id, index, 170)).minutes();
            add_comment(post, reply, posted_at, users, Some(&root)).await?;
        }
    }

    Ok(())
}

async fn add_comment(
    post: &Post,
    comment: &Thread,
    posted_at: Timestamp,
    users: &HashMap<&str, &User>,
    reply_to: Option<&Comment>,
) -> laravel::Result<Comment> {
    let author = users[comment.by.as_str()];
    let posted_at = posted_at.min(laravel::now().timestamp());
    let mut added = comments::add(author, post, &comment.body, reply_to).await?;
    update!(added {
        created_at: posted_at,
        updated_at: posted_at
    })
    .await?;

    Ok(added)
}

/// Has at least two of the other pen names react to the story.
async fn add_reactions(post: &Post, users: &[User]) -> laravel::Result<()> {
    let readers: Vec<_> = users.iter().filter(|user| user.id != post.user_id).collect();
    let count = 2 + spread(post.id, 0, readers.len() as i64 - 1) as usize;

    for (index, reader) in readers
        .into_iter()
        .cycle()
        .skip(post.id as usize % 5)
        .take(count)
        .enumerate()
    {
        let (reaction, ..) = ReactionType::ALL[spread(post.id, index, ReactionType::ALL.len() as i64) as usize];
        reactions::react(reader, post, reaction).await?;
    }

    Ok(())
}

/// Has each pen name follow the next three, with notifications on for the first.
async fn add_follows(users: &[User]) -> laravel::Result<()> {
    for (index, follower) in users.iter().enumerate() {
        for offset in 1..=3 {
            let author = &users[(index + offset) % users.len()];

            Follow::first_or_create(
                Follow::follower_id.eq(follower.id) & Follow::author_id.eq(author.id),
                create!(Follow {
                    notify: offset == 1,
                    ..
                }),
            )
            .await?;
        }
    }

    Ok(())
}

/// A number below `limit` that looks random but is the same on every run.
fn spread(seed: i64, index: usize, limit: i64) -> i64 {
    ((seed * 7_919 + index as i64 * 104_729) * 31 + 17).rem_euclid(limit.max(1))
}
