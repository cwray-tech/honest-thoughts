<?php

namespace App\Actions\Comments;

use App\Models\Comment;
use App\Models\Post;
use App\Models\User;

class AddComment
{
    /**
     * Add a comment to a post. Replies always join the thread of the top-level comment.
     */
    public function handle(User $author, Post $post, string $body, ?Comment $replyTo = null): Comment
    {
        return $post->comments()->create([
            'user_id' => $author->id,
            'parent_id' => $replyTo === null ? null : ($replyTo->parent_id ?? $replyTo->id),
            'body' => trim($body),
        ]);
    }
}
