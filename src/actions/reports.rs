use laravel::db;
use laravel::model::{create, update};
use laravel::validation::InvalidInput;

use crate::models::{Comment, Post, PostStatus, Report, ReportReason, ReportResolution, ReportStatus, User};

/// Reports a story to the moderators. A reader can only report a story once.
pub async fn report_story(
    reporter: &User,
    post: &Post,
    reason: ReportReason,
    details: Option<String>,
) -> laravel::Result<()> {
    let is_repeated = Report::query()
        .filter(Report::post_id.eq(post.id) & Report::comment_id.is_null() & Report::reporter_id.eq(reporter.id))
        .exists()
        .await?;

    if is_repeated {
        return Err(invalid("reason", "You have already reported this story."));
    }

    create!(Report {
        post: post,
        reporter: reporter,
        reason: reason,
        details: details
    })
    .await?;

    Ok(())
}

/// Reports a comment to the moderators. A reader can only report a comment once.
pub async fn report_comment(
    reporter: &User,
    comment: &Comment,
    reason: ReportReason,
    details: Option<String>,
) -> laravel::Result<()> {
    let is_repeated = Report::query()
        .filter(Report::comment_id.eq(comment.id) & Report::reporter_id.eq(reporter.id))
        .exists()
        .await?;

    if is_repeated {
        return Err(invalid("reason", "You have already reported this comment."));
    }

    create!(Report {
        post_id: comment.post_id,
        comment_id: comment.id,
        reporter: reporter,
        reason: reason,
        details: details,
    })
    .await?;

    Ok(())
}

/// Carries out a moderator's decision and closes the reports that it settles:
///
/// - Dismissing closes only this report.
/// - Hiding the story closes every open report on it, including those about its comments.
/// - Marking the story mature closes the open reports about the story itself.
/// - Removing the comment closes every open report about that comment.
pub async fn resolve(report: &Report, moderator: &User, resolution: ReportResolution) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let on_story = Report::is_open() & Report::post_id.eq(report.post_id);

    db::transaction(async |_tx| {
        let settled = match resolution {
            ReportResolution::Dismiss => Report::id.eq(report.id),
            ReportResolution::HidePost => {
                update!(Post::query().filter(Post::id.eq(report.post_id)) {
                    status: PostStatus::Hidden,
                    hidden_at: now,
                    hidden_reason: report.reason.label(),
                })
                .await?;

                on_story
            }
            ReportResolution::MarkMature => {
                update!(Post::query().filter(Post::id.eq(report.post_id)) { is_mature: true }).await?;

                on_story & Report::comment_id.is_null()
            }
            ReportResolution::RemoveComment => {
                let Some(comment_id) = report.comment_id else {
                    return Err(invalid(
                        "resolution",
                        "Only reports about a comment can remove a comment.",
                    ));
                };

                update!(Comment::query().filter(Comment::id.eq(comment_id)) {
                    hidden_at: now,
                    hidden_reason: report.reason.label(),
                })
                .await?;

                Report::is_open() & Report::comment_id.eq(comment_id)
            }
        };
        let status = if resolution == ReportResolution::Dismiss {
            ReportStatus::Dismissed
        } else {
            ReportStatus::Actioned
        };

        update!(Report::query().filter(settled) {
            status: status,
            resolved_by: moderator.id,
            resolved_at: now,
        })
        .await?;

        Ok(())
    })
    .await
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message);

    errors.into()
}
