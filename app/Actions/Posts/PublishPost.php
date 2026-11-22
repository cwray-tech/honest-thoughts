<?php

namespace App\Actions\Posts;

use App\Contracts\ContentModerator;
use App\Enums\PostStatus;
use App\Jobs\NotifyFollowersOfNewStory;
use App\Models\Post;
use Illuminate\Validation\ValidationException;

class PublishPost
{
    public function __construct(private ContentModerator $moderator) {}

    /**
     * Publish a post, applying the author's mature label and the moderator's verdict.
     *
     * The share quote, when given, replaces the title on the story's link preview image.
     *
     * @throws ValidationException
     */
    public function handle(Post $post, bool $isMature, bool $commentsEnabled = true, ?string $shareQuote = null): Post
    {
        if ($post->title === '') {
            throw ValidationException::withMessages(['title' => __('Give your story a title before publishing.')]);
        }

        if (blank($post->excerpt)) {
            throw ValidationException::withMessages(['body' => __('Write something before publishing.')]);
        }

        $post->is_mature = $isMature;
        $post->comments_enabled = $commentsEnabled;
        $post->share_quote = $shareQuote;

        $verdict = $this->moderator->moderate($post);

        if ($verdict->isMature) {
            $post->is_mature = true;
        }

        if ($verdict->requiresReview) {
            $post->status = PostStatus::Hidden;
            $post->hidden_at = now();
            $post->hidden_reason = $verdict->reason;
        } else {
            $post->status = PostStatus::Published;
        }

        $isFirstPublish = $post->published_at === null && $post->status === PostStatus::Published;

        $post->published_at ??= now();
        $post->save();

        if ($isFirstPublish) {
            NotifyFollowersOfNewStory::dispatch($post)->afterCommit();
        }

        return $post;
    }
}
