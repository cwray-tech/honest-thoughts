use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::share_images;
use crate::http::handlers::share_images as images;
use crate::http::resources::{AuthorResource, CommentResource, PostResource};
use crate::models::{Comment, FollowState, Post, Reaction, ReactionType, ReportReason, User};
use crate::policies::PostPolicy;

/// A story, or the mature content gate when the reader has not opted in.
pub async fn show(author: User, post: Post, request: Request) -> laravel::Result<Page> {
    let viewer: Option<User> = request.user().await?;

    if !PostPolicy::view(viewer.as_ref(), &post) {
        return Err(laravel::abort(404));
    }

    if !post.is_readable_by(viewer.as_ref()) {
        return Ok(inertia::render(
            "posts/MatureGate",
            props! { author => AuthorResource::from(&author) },
        ));
    }

    let (can_report, can_react, can_comment) = match &viewer {
        Some(viewer) => (
            viewer.can(PostPolicy::report, &post).await?,
            viewer.can(PostPolicy::react, &post).await?,
            viewer.can(PostPolicy::comment, &post).await?,
        ),
        None => (false, false, false),
    };
    let post_id = post.id;
    let author_id = author.id;
    let viewer_id = viewer.as_ref().map(|viewer| viewer.id);
    let open_graph = open_graph(&author, &post)?;
    let reaction_types =
        ReactionType::ALL.map(|(value, label, emoji)| json!({ "value": value, "label": label, "emoji": emoji }));

    Ok(inertia::render(
        "posts/Show",
        props! {
            post => PostResource::new(&post, &author),
            isAuthor => post.is_owned_by(viewer.as_ref()),
            follow => inertia::lazy(async move || FollowState::between(viewer_id, author_id).await),
            canReport => can_report,
            canReact => can_react,
            canComment => can_comment,
            commentsEnabled => post.comments_enabled,
            commentsCount => inertia::lazy(async move || {
                Comment::query().filter(Comment::post_id.eq(post_id) & Comment::is_visible()).count().await
            }),
            reactions => inertia::lazy(async move || reaction_summary(post_id, viewer_id).await),
            comments => inertia::scroll_with(async move || {
                let threads = Comment::query()
                    .filter(Comment::threads_of(&post))
                    .with(Comment::author)
                    .with(Comment::replies
                        .query(|replies| replies.order_by(Comment::created_at).order_by(Comment::id))
                        .with(Comment::author))
                    .order_by(Comment::created_at)
                    .order_by(Comment::id)
                    .paginate(20)
                    .await?;

                Ok::<_, laravel::Error>(threads.map(|thread| CommentResource::thread(&thread, &post, viewer.as_ref())))
            }),
            reactionTypes => reaction_types,
            reportReasons => ReportReason::ALL.map(|reason| json!({ "value": reason, "label": reason.label() })),
        },
    )
    .with_view_data("open_graph", open_graph))
}

async fn reaction_summary(post_id: i64, viewer_id: Option<i64>) -> laravel::Result<Value> {
    let reactions = Reaction::query().filter(Reaction::post_id.eq(post_id)).get().await?;
    let mut counts = BTreeMap::new();

    for reaction in &reactions {
        *counts.entry(reaction.r#type).or_insert(0_u64) += 1;
    }

    let mine = reactions.iter().find(|reaction| Some(reaction.user_id) == viewer_id);

    Ok(json!({ "counts": counts, "mine": mine.map(|reaction| reaction.r#type) }))
}

/// The Open Graph tags for link previews, only for stories anyone may read.
fn open_graph(author: &User, post: &Post) -> laravel::Result<Option<Value>> {
    if !post.is_readable_by(None) {
        return Ok(None);
    }

    let image = route!(images::show, author, post)?;

    Ok(Some(json!({
        "type": "article",
        "title": post.title,
        "description": post.excerpt,
        "url": route!(self::show, author, post)?.to_string(),
        "image": format!("{image}?v={}", share_images::version_of(post)),
    })))
}
