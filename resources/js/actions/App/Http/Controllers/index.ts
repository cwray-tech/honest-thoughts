import FeedController from './FeedController'
import MatureContentController from './MatureContentController'
import ReportController from './ReportController'
import ReactionController from './ReactionController'
import CommentController from './CommentController'
import CommentReportController from './CommentReportController'
import FollowingController from './FollowingController'
import FollowController from './FollowController'
import FollowNotificationController from './FollowNotificationController'
import NotificationController from './NotificationController'
import Write from './Write'
import Admin from './Admin'
import Settings from './Settings'
import AuthorController from './AuthorController'
import PostController from './PostController'
const Controllers = {
    FeedController: Object.assign(FeedController, FeedController),
MatureContentController: Object.assign(MatureContentController, MatureContentController),
ReportController: Object.assign(ReportController, ReportController),
ReactionController: Object.assign(ReactionController, ReactionController),
CommentController: Object.assign(CommentController, CommentController),
CommentReportController: Object.assign(CommentReportController, CommentReportController),
FollowingController: Object.assign(FollowingController, FollowingController),
FollowController: Object.assign(FollowController, FollowController),
FollowNotificationController: Object.assign(FollowNotificationController, FollowNotificationController),
NotificationController: Object.assign(NotificationController, NotificationController),
Write: Object.assign(Write, Write),
Admin: Object.assign(Admin, Admin),
Settings: Object.assign(Settings, Settings),
AuthorController: Object.assign(AuthorController, AuthorController),
PostController: Object.assign(PostController, PostController),
}

export default Controllers