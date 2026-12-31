use app::models::{Comment, Post, PostStatus, Report, ReportReason, ReportStatus, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn story_reports(post: &Post) -> String {
    format!("/posts/{}/reports", post.id)
}

fn comment_reports(comment: &Comment) -> String {
    format!("/comments/{}/reports", comment.id)
}

fn queue_entry(report: &Report) -> String {
    format!("/admin/reports/{}", report.id)
}

async fn moderator() -> laravel::Result<User> {
    User::factory().admin().create().await
}

async fn status_of(report: &Report) -> laravel::Result<ReportStatus> {
    Ok(Report::find_or_fail(report.id).await?.status)
}

async fn resolve(app: &Application, report: &Report, resolution: &'static str) -> laravel::Result<User> {
    let moderator = moderator().await?;
    app.patch(queue_entry(report))
        .acting_as(&moderator)
        .form([("resolution", resolution)])
        .await
        .assert_redirect();

    Ok(moderator)
}

#[laravel::test]
async fn a_reader_can_report_a_story_once(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let reader = User::factory().create().await?;

    app.post(story_reports(&post))
        .acting_as(&reader)
        .form([("reason", "illegal"), ("details", "Doxxes someone.")])
        .await
        .assert_redirect();
    app.post(story_reports(&post))
        .acting_as(&reader)
        .json(json!({ "reason": "spam" }))
        .await
        .assert_invalid_messages(&[("reason", "You have already reported this story.")]);

    assert_eq!(Report::query().count().await?, 1);
    let report = Report::query().first_or_fail().await?;
    assert_eq!((report.post_id, report.reporter_id), (post.id, reader.id));
    assert_eq!(report.comment_id, None);
    assert_eq!(report.reason, ReportReason::Illegal);
    assert_eq!(report.details.as_deref(), Some("Doxxes someone."));
    assert_eq!(report.status, ReportStatus::Open);

    Ok(())
}

#[laravel::test]
async fn a_reader_can_report_a_comment_once_and_its_story_separately(app: Application) -> laravel::Result<()> {
    let comment = Comment::factory().create().await?;
    let post = Post::find_or_fail(comment.post_id).await?;
    let reader = User::factory().create().await?;

    for path in [story_reports(&post), comment_reports(&comment)] {
        app.post(&path)
            .acting_as(&reader)
            .form([("reason", "harassment")])
            .await
            .assert_redirect();
    }
    app.post(comment_reports(&comment))
        .acting_as(&reader)
        .json(json!({ "reason": "spam" }))
        .await
        .assert_invalid_messages(&[("reason", "You have already reported this comment.")]);

    let reports = Report::query().order_by(Report::id).get().await?;
    let subjects: Vec<_> = reports.iter().map(|it| (it.post_id, it.comment_id)).collect();
    assert_eq!(subjects, [(post.id, None), (post.id, Some(comment.id))]);

    Ok(())
}

#[laravel::test]
async fn a_report_needs_a_known_reason_and_short_details(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let reader = User::factory().create().await?;

    for (input, field) in [
        (json!({}), "reason"),
        (json!({ "reason": "boring" }), "reason"),
        (json!({ "reason": "spam", "details": "a".repeat(1001) }), "details"),
    ] {
        app.post(story_reports(&post))
            .acting_as(&reader)
            .json(input)
            .await
            .assert_invalid(&[field]);
    }
    assert_eq!(Report::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn only_other_readers_can_report_what_they_can_see(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let draft = Post::factory().draft().create().await?;
    let post = Post::factory().create().await?;
    let mature = Post::factory().mature().create().await?;
    let comment = create!(Comment::factory() { post: &post }).await?;
    let gated = create!(Comment::factory() { post: &mature }).await?;
    let removed = create!(Comment::factory() { post: &post, hidden_at: laravel::now() }).await?;
    let mut deleted = create!(Comment::factory() { post: &post }).await?;
    deleted.soft_delete().await?;
    let story_author = User::find_or_fail(post.user_id).await?;
    let commenter = User::find_or_fail(comment.user_id).await?;

    for (path, user) in [
        (story_reports(&post), &story_author),
        (story_reports(&draft), &reader),
        (comment_reports(&comment), &commenter),
        (comment_reports(&gated), &reader),
        (comment_reports(&removed), &reader),
    ] {
        app.post(&path)
            .acting_as(user)
            .form([("reason", "spam")])
            .await
            .assert_forbidden();
    }
    app.post(comment_reports(&deleted))
        .acting_as(&reader)
        .form([("reason", "spam")])
        .await
        .assert_not_found();
    for path in [story_reports(&post), comment_reports(&comment)] {
        app.post(&path)
            .form([("reason", "spam")])
            .await
            .assert_redirect_to("/login");
    }
    assert_eq!(Report::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_story_page_offers_reporting_to_other_readers(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let author = User::find_or_fail(post.user_id).await?;
    let commenter = User::factory().create().await?;
    create!(Comment::factory() { post: &post, author: &commenter }).await?;
    let page = format!("/@{}/{}", author.username, post.slug);

    for (viewer, can_report_story, can_report_comment) in [
        (Some(User::factory().create().await?), true, true),
        (Some(author), false, true),
        (Some(commenter), true, false),
        (None, false, false),
    ] {
        let request = app.get(&page);
        let response = match &viewer {
            Some(viewer) => request.acting_as(viewer).await,
            None => request.await,
        };
        response
            .assert_inertia()
            .equals("canReport", can_report_story)
            .equals("comments.data.0.can_report", can_report_comment)
            .has_count("reportReasons", 5)
            .equals(
                "reportReasons.1",
                json!({ "value": "unlabelled_mature", "label": "Mature content not labelled" }),
            );
    }

    Ok(())
}

#[laravel::test]
async fn only_moderators_can_open_the_queue(app: Application) -> laravel::Result<()> {
    let report = Report::factory().create().await?;
    let reader = User::factory().create().await?;

    app.get("/admin/reports").await.assert_redirect_to("/login");
    app.get("/admin/reports").acting_as(&reader).await.assert_forbidden();
    app.patch(queue_entry(&report))
        .acting_as(&reader)
        .form([("resolution", "hide_post")])
        .await
        .assert_forbidden();

    let post = Post::find_or_fail(report.post_id).await?;
    assert_eq!(post.status, PostStatus::Published);
    assert_eq!(status_of(&report).await?, ReportStatus::Open);

    Ok(())
}

#[laravel::test]
async fn the_queue_lists_open_reports_without_naming_the_reporter(app: Application) -> laravel::Result<()> {
    let mut comment = Comment::factory().create().await?;
    let on_story = Report::factory().create().await?;
    let on_comment = create!(Report::factory() {
        post_id: comment.post_id,
        comment_id: comment.id,
        details: "Rude.",
    })
    .await?;
    create!(Report::factory() { status: ReportStatus::Dismissed }).await?;
    let reporter = User::find_or_fail(on_comment.reporter_id).await?;

    // Moderators still see what was deleted since...
    comment.soft_delete().await?;
    Post::find_or_fail(on_story.post_id).await?.soft_delete().await?;

    app.get("/admin/reports")
        .acting_as(&moderator().await?)
        .await
        .assert_dont_see(&reporter.username)
        .assert_dont_see(&reporter.email_hash)
        .assert_inertia()
        .component("admin/Reports")
        .has_count("reports.data", 2)
        .equals("reports.data.0.id", on_story.id)
        .equals("reports.data.0.reason", "Spam")
        .equals("reports.data.0.comment", json!(null))
        .equals("reports.data.0.post.is_deleted", true)
        .equals("reports.data.1.details", "Rude.")
        .equals("reports.data.1.comment.body", comment.body.as_str())
        .equals("reports.data.1.comment.is_removed", true)
        .equals("reports.next_page_url", json!(null));

    Ok(())
}

#[laravel::test]
async fn hiding_a_story_closes_every_open_report_on_it(app: Application) -> laravel::Result<()> {
    let comment = Comment::factory().create().await?;
    let first = create!(Report::factory() { post_id: comment.post_id }).await?;
    let second = create!(Report::factory() { post_id: comment.post_id, comment_id: comment.id }).await?;
    let dismissed = create!(Report::factory() {
        post_id: comment.post_id,
        status: ReportStatus::Dismissed,
    })
    .await?;
    let elsewhere = Report::factory().create().await?;

    let moderator = resolve(&app, &first, "hide_post").await?;

    let post = Post::find_or_fail(comment.post_id).await?;
    assert_eq!(post.status, PostStatus::Hidden);
    assert!(post.hidden_at.is_some());
    assert_eq!(post.hidden_reason.as_deref(), Some("Spam"));
    let resolved = Report::find_or_fail(first.id).await?;
    assert_eq!(resolved.status, ReportStatus::Actioned);
    assert_eq!(resolved.resolved_by, Some(moderator.id));
    assert!(resolved.resolved_at.is_some());
    assert_eq!(status_of(&second).await?, ReportStatus::Actioned);
    assert_eq!(status_of(&dismissed).await?, ReportStatus::Dismissed);
    assert_eq!(status_of(&elsewhere).await?, ReportStatus::Open);
    let untouched = Post::find_or_fail(elsewhere.post_id).await?;
    assert_eq!(untouched.status, PostStatus::Published);

    Ok(())
}

#[laravel::test]
async fn marking_a_story_mature_keeps_it_published(app: Application) -> laravel::Result<()> {
    let comment = Comment::factory().create().await?;
    let on_story = create!(Report::factory() { post_id: comment.post_id }).await?;
    let on_comment = create!(Report::factory() { post_id: comment.post_id, comment_id: comment.id }).await?;

    resolve(&app, &on_story, "mark_mature").await?;

    let post = Post::find_or_fail(comment.post_id).await?;
    assert_eq!(post.status, PostStatus::Published);
    assert!(post.is_mature);
    assert_eq!(status_of(&on_story).await?, ReportStatus::Actioned);
    assert_eq!(status_of(&on_comment).await?, ReportStatus::Open);

    Ok(())
}

#[laravel::test]
async fn removing_a_comment_closes_only_its_reports(app: Application) -> laravel::Result<()> {
    let comment = Comment::factory().create().await?;
    let other_comment = create!(Comment::factory() { post_id: comment.post_id }).await?;
    let first = create!(Report::factory() { post_id: comment.post_id, comment_id: comment.id }).await?;
    let second = create!(Report::factory() { post_id: comment.post_id, comment_id: comment.id }).await?;
    let on_story = create!(Report::factory() { post_id: comment.post_id }).await?;

    resolve(&app, &first, "remove_comment").await?;

    assert!(Comment::find_or_fail(comment.id).await?.hidden_at.is_some());
    assert!(Comment::find_or_fail(other_comment.id).await?.hidden_at.is_none());
    assert_eq!(status_of(&first).await?, ReportStatus::Actioned);
    assert_eq!(status_of(&second).await?, ReportStatus::Actioned);
    assert_eq!(status_of(&on_story).await?, ReportStatus::Open);

    // A report about the story itself has no comment to remove...
    app.patch(queue_entry(&on_story))
        .acting_as(&moderator().await?)
        .json(json!({ "resolution": "remove_comment" }))
        .await
        .assert_invalid_messages(&[("resolution", "Only reports about a comment can remove a comment.")]);
    assert_eq!(status_of(&on_story).await?, ReportStatus::Open);

    Ok(())
}

#[laravel::test]
async fn dismissing_a_report_leaves_everything_else_alone(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let dismissed = create!(Report::factory() { post: &post }).await?;
    let other = create!(Report::factory() { post: &post }).await?;

    resolve(&app, &dismissed, "dismiss").await?;

    assert_eq!(status_of(&dismissed).await?, ReportStatus::Dismissed);
    assert_eq!(status_of(&other).await?, ReportStatus::Open);
    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.status, PostStatus::Published);

    Ok(())
}
