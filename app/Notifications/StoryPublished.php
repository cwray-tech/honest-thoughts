<?php

namespace App\Notifications;

use App\Models\Post;
use App\Models\User;
use Illuminate\Bus\Queueable;
use Illuminate\Notifications\Notification;

class StoryPublished extends Notification
{
    use Queueable;

    /**
     * Create a new notification instance.
     */
    public function __construct(public Post $post) {}

    /**
     * Get the notification's delivery channels.
     *
     * @return array<int, string>
     */
    public function via(User $notifiable): array
    {
        return ['database'];
    }

    /**
     * Get the public details of the story. Only pen names are stored, never private account details.
     *
     * @return array{post_id: int, title: string, excerpt: string|null, slug: string, author: array{name: string, username: string}}
     */
    public function toArray(User $notifiable): array
    {
        return [
            'post_id' => $this->post->id,
            'title' => $this->post->title,
            'excerpt' => $this->post->excerpt,
            'slug' => $this->post->slug,
            'author' => [
                'name' => $this->post->author->name,
                'username' => $this->post->author->username,
            ],
        ];
    }
}
