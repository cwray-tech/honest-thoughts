<?php

namespace App\Jobs;

use App\Enums\PostStatus;
use App\Models\Post;
use App\Notifications\StoryPublished;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Support\Facades\Notification;

class NotifyFollowersOfNewStory implements ShouldQueue
{
    use Queueable;

    /**
     * Create a new job instance.
     */
    public function __construct(public Post $post) {}

    /**
     * Notify every follower who asked to hear when this author publishes.
     */
    public function handle(): void
    {
        if ($this->post->status !== PostStatus::Published) {
            return;
        }

        $notification = new StoryPublished($this->post);

        $this->post->author->followers()
            ->wherePivot('notify', true)
            ->when($this->post->is_mature, fn ($query) => $query->whereNotNull('mature_content_confirmed_at'))
            ->chunkById(500, function (Collection $subscribers) use ($notification): void {
                Notification::send($subscribers, $notification);
            }, 'users.id', 'id');
    }
}
