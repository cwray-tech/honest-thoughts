use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Sometimes};
use serde_json::{Value, json};

use crate::actions::posts::{self, Changes};
use crate::actions::stories;
use crate::actions::story_pages::page_starts;
use crate::http::resources::DraftResource;
use crate::models::{Post, User};
use crate::policies::PostPolicy;

const MAX_BODY_BYTES: usize = 512_000;

/// MySQL refuses to store JSON nested deeper than this.
const MAX_BODY_DEPTH: usize = 100;

/// The author's drafts and published stories.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let stories = Post::query()
        .filter(Post::user_id.eq(user.id) & Post::is_not_deleted())
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .get()
        .await?;
    let stories: Vec<_> = stories.into_iter().map(DraftResource::from).collect();

    Ok(inertia::render("write/Index", props! { stories }))
}

/// Starts a new draft and opens it in the editor.
pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let post = posts::create_draft(&user).await?;

    Ok(redirect!(self::edit, &post))
}

pub async fn edit(user: Authenticated<User>, post: Post) -> laravel::Result<Page> {
    user.authorize(PostPolicy::update, &post).await?;

    Ok(inertia::render(
        "write/Edit",
        props! {
            pageStarts => page_starts(stories::blocks(post.body.as_ref())),
            story => DraftResource::from(post),
        },
    ))
}

#[laravel::input]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct UpdateStory {
    #[validate(max_length(200))]
    title: Sometimes<Option<String>>,
    body: Sometimes<Option<StoryDocument>>,
    is_mature: Sometimes<bool>,
}

/// A Tiptap document. Its other properties are dropped, as in the PHP app.
#[laravel::input]
#[derive(Clone)]
pub struct StoryDocument {
    #[validate(required, one_of(["doc"]))]
    r#type: String,
    content: Option<Vec<Value>>,
}

impl From<StoryDocument> for Value {
    fn from(document: StoryDocument) -> Self {
        match document.content {
            Some(content) => json!({ "type": document.r#type, "content": content }),
            None => json!({ "type": document.r#type }),
        }
    }
}

/// Autosaves the editor's latest changes.
pub async fn update(mut post: Post, Valid(input): Valid<UpdateStory>) -> laravel::Result<Json<Value>> {
    let body = input.body.present().map(|body| body.clone().map(Value::from));

    if let Some(Some(body)) = &body {
        let problem = if body.to_string().len() > MAX_BODY_BYTES {
            Some("This story is too long to save.")
        } else if json_depth(body) > MAX_BODY_DEPTH {
            Some("This story has too many quotes or lists inside each other to save.")
        } else {
            None
        };

        if let Some(problem) = problem {
            let mut errors = InvalidInput::new();
            errors.add("body", problem);

            return Err(errors.into());
        }
    }

    let changes = Changes {
        title: input.title.present().map(|title| title.clone().unwrap_or_default()),
        body,
        is_mature: input.is_mature.present().copied(),
    };
    posts::save_changes(&mut post, changes).await?;

    Ok(Json(json!({
        "slug": post.slug,
        "excerpt": post.excerpt,
        "saved_at": post.updated_at,
        "page_starts": page_starts(stories::blocks(post.body.as_ref())),
    })))
}

/// Counts levels as MySQL's `JSON_DEPTH` does: text or an empty list is one level.
fn json_depth(value: &Value) -> usize {
    let deepest = match value {
        Value::Array(items) => items.iter().map(json_depth).max(),
        Value::Object(fields) => fields.values().map(json_depth).max(),
        _ => None,
    };

    1 + deepest.unwrap_or(0)
}

/// Deletes a story. Its row stays, so open reports keep their evidence.
pub async fn destroy(user: Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    post.soft_delete().await?;
    inertia::flash("toast", json!({ "type": "success", "message": "Story deleted." }))?;

    Ok(redirect!(self::index))
}
