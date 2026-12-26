use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;

use crate::actions::story_pages::StoryPages;
use crate::models::{
    Comment, Follow, FollowState, Notification, PenName, Post, PostStatus, ReadingPlace, Report, StoryPublished, User,
};
use crate::policies::CommentPolicy;

#[derive(Serialize)]
pub struct AuthorResource {
    username: String,
    name: String,
    bio: Option<String>,
}

impl From<&User> for AuthorResource {
    fn from(user: &User) -> Self {
        Self {
            username: user.username.clone(),
            name: user.name.clone(),
            bio: user.bio.clone(),
        }
    }
}

/// An author in the reader's own list of followed authors.
#[derive(Serialize)]
pub struct FollowedAuthorResource {
    #[serde(flatten)]
    author: AuthorResource,
    follow: FollowState,
}

impl From<&Follow> for FollowedAuthorResource {
    fn from(follow: &Follow) -> Self {
        Self {
            author: (&*follow.author).into(),
            follow: follow.into(),
        }
    }
}

#[derive(Serialize)]
pub struct PostSummaryResource {
    id: i64,
    title: String,
    slug: String,
    excerpt: Option<String>,
    reading_time_minutes: u16,
    is_mature: bool,
    published_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<AuthorResource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    comments_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reactions_count: Option<u64>,
}

impl PostSummaryResource {
    fn new(post: &Post, author: &User) -> Self {
        Self {
            id: post.id,
            title: post.title.clone(),
            slug: post.slug.clone(),
            excerpt: post.excerpt.clone(),
            reading_time_minutes: post.reading_time_minutes,
            is_mature: post.is_mature,
            published_at: post.published_at,
            author: Some(author.into()),
            comments_count: None,
            reactions_count: None,
        }
    }

    /// The story in a list, whose query loaded its author and counted its comments and reactions.
    pub fn listed(post: &Post) -> Self {
        Self {
            comments_count: Some(post.comments.count()),
            reactions_count: Some(post.reactions.count()),
            ..Self::new(post, &post.author)
        }
    }

    /// The story in a list on its author's own profile, which already names them.
    pub fn on_profile(post: &Post) -> Self {
        Self {
            author: None,
            ..Self::listed(post)
        }
    }
}

/// One page of a story. Its `body_html` leaves out the other pages.
#[derive(Serialize)]
pub struct PostResource {
    #[serde(flatten)]
    summary: PostSummaryResource,
    body_html: Option<String>,
    page: usize,
    pages_count: usize,
    status: PostStatus,
}

impl PostResource {
    pub fn new(post: &Post, author: &User, pages: &StoryPages<'_>, page: usize) -> Self {
        Self {
            summary: PostSummaryResource::new(post, author),
            body_html: pages.html(page),
            page,
            pages_count: pages.count(),
            status: post.status,
        }
    }
}

/// A story in the reader's own list of stories they are in the middle of.
#[derive(Serialize)]
pub struct ReadingPlaceResource {
    post: PostSummaryResource,
    page: usize,
    pages_count: usize,
}

impl From<&ReadingPlace> for ReadingPlaceResource {
    fn from(place: &ReadingPlace) -> Self {
        let pages = StoryPages::of(&place.post);

        Self {
            post: PostSummaryResource::new(&place.post, &place.post.author),
            page: pages.nearest_to(place.page as usize),
            pages_count: pages.count(),
        }
    }
}

/// A comment as readers see it. Removed comments keep their place in the thread but expose
/// neither their text nor their author.
#[derive(Serialize)]
pub struct CommentResource {
    id: i64,
    body: Option<String>,
    is_removed: bool,
    author: Option<AuthorResource>,
    is_post_author: bool,
    created_at: Timestamp,
    can_delete: bool,
    can_report: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    replies: Option<Vec<CommentResource>>,
}

impl CommentResource {
    pub fn thread(comment: &Comment, post: &Post, viewer: Option<&User>) -> Self {
        let replies = comment
            .replies
            .iter()
            .map(|reply| Self::new(reply, post, viewer))
            .collect();

        Self {
            replies: Some(replies),
            ..Self::new(comment, post, viewer)
        }
    }

    fn new(comment: &Comment, post: &Post, viewer: Option<&User>) -> Self {
        let is_removed = comment.is_removed();

        Self {
            id: comment.id,
            body: (!is_removed).then(|| comment.body.clone()),
            is_removed,
            author: (!is_removed).then(|| (&*comment.author).into()),
            is_post_author: !is_removed && comment.user_id == post.user_id,
            created_at: comment.created_at,
            can_delete: !is_removed && viewer.is_some_and(|viewer| viewer.id == comment.user_id),
            can_report: viewer.is_some_and(|viewer| CommentPolicy::allows_reporting(viewer, comment, post)),
            replies: None,
        }
    }
}

/// A story as its author sees it in the editor and in their list of stories.
#[derive(Serialize)]
pub struct DraftResource {
    id: i64,
    title: String,
    slug: String,
    body: Option<Value>,
    excerpt: Option<String>,
    share_quote: Option<String>,
    is_mature: bool,
    comments_enabled: bool,
    status: PostStatus,
    hidden_reason: Option<String>,
    reading_time_minutes: u16,
    published_at: Option<Timestamp>,
    updated_at: Timestamp,
}

impl From<Post> for DraftResource {
    fn from(post: Post) -> Self {
        Self {
            id: post.id,
            title: post.title,
            slug: post.slug,
            body: post.body,
            excerpt: post.excerpt,
            share_quote: post.share_quote,
            is_mature: post.is_mature,
            comments_enabled: post.comments_enabled,
            status: post.status,
            hidden_reason: post.hidden_reason,
            reading_time_minutes: post.reading_time_minutes,
            published_at: post.published_at,
            updated_at: post.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct NotificationResource {
    id: Uuid,
    data: StoryPublished,
    read_at: Option<Timestamp>,
    created_at: Timestamp,
}

impl From<Notification> for NotificationResource {
    fn from(notification: Notification) -> Self {
        Self {
            id: notification.id,
            data: notification.data.0,
            read_at: notification.read_at,
            created_at: notification.created_at,
        }
    }
}

/// An open report as moderators see it. It never says who filed the report.
#[derive(Serialize)]
pub struct QueuedReportResource {
    id: i64,
    reason: &'static str,
    details: Option<String>,
    created_at: Timestamp,
    comment: Option<ReportedComment>,
    post: ReportedPost,
}

#[derive(Serialize)]
struct ReportedComment {
    id: i64,
    body: String,
    is_removed: bool,
    author: PenName,
}

#[derive(Serialize)]
struct ReportedPost {
    id: i64,
    title: String,
    slug: String,
    excerpt: Option<String>,
    is_mature: bool,
    status: PostStatus,
    is_deleted: bool,
    author: PenName,
}

impl From<&Report> for QueuedReportResource {
    fn from(report: &Report) -> Self {
        let post = &*report.post;

        Self {
            id: report.id,
            reason: report.reason.label(),
            details: report.details.clone(),
            created_at: report.created_at,
            comment: report.comment.as_ref().map(|comment| ReportedComment {
                id: comment.id,
                body: comment.body.clone(),
                is_removed: comment.is_removed(),
                author: (&*comment.author).into(),
            }),
            post: ReportedPost {
                id: post.id,
                title: post.title.clone(),
                slug: post.slug.clone(),
                excerpt: post.excerpt.clone(),
                is_mature: post.is_mature,
                status: post.status,
                is_deleted: post.deleted_at.is_some(),
                author: (&*post.author).into(),
            },
        }
    }
}
