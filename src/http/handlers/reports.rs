use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::reports;
use crate::http::resources::QueuedReportResource;
use crate::models::{Comment, Post, Report, ReportReason, ReportResolution, User};
use crate::policies::{CommentPolicy, PostPolicy};

#[laravel::input]
#[validate(authorize(PostPolicy::report, route("post")))]
pub struct ReportStory {
    reason: ReportReason,
    #[validate(max_length(1000))]
    details: Option<String>,
}

pub async fn store_for_story(
    Authenticated(reporter): Authenticated<User>,
    post: Post,
    Valid(input): Valid<ReportStory>,
) -> laravel::Result<Redirect> {
    reports::report_story(&reporter, &post, input.reason, input.details).await?;
    toast("Thanks. A moderator will review this story.")?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authorize(CommentPolicy::report, route("comment")))]
pub struct ReportComment {
    reason: ReportReason,
    #[validate(max_length(1000))]
    details: Option<String>,
}

pub async fn store_for_comment(
    Authenticated(reporter): Authenticated<User>,
    comment: Comment,
    Valid(input): Valid<ReportComment>,
) -> laravel::Result<Redirect> {
    reports::report_comment(&reporter, &comment, input.reason, input.details).await?;
    toast("Thanks. A moderator will review this comment.")?;

    Ok(Redirect::back())
}

/// The queue of open reports, oldest first.
pub async fn index() -> laravel::Result<Page> {
    let reports = Report::query()
        .filter(Report::is_open())
        .with(Report::post.with(Post::author))
        .with(Report::comment.with(Comment::author))
        .order_by(Report::created_at)
        .order_by(Report::id)
        .paginate(25)
        .await?
        .map(|report| QueuedReportResource::from(&report));

    Ok(inertia::render("admin/Reports", props! { reports }))
}

/// The routes only let moderators get this far.
#[laravel::input]
#[validate(authenticated)]
pub struct ResolveReport {
    resolution: ReportResolution,
}

pub async fn update(
    Authenticated(moderator): Authenticated<User>,
    report: Report,
    Valid(input): Valid<ResolveReport>,
) -> laravel::Result<Redirect> {
    reports::resolve(&report, &moderator, input.resolution).await?;
    toast("Report resolved.")?;

    Ok(Redirect::back())
}

fn toast(message: &str) -> laravel::Result<()> {
    inertia::flash("toast", json!({ "type": "success", "message": message }))
}
