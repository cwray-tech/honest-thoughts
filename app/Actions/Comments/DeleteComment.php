<?php

namespace App\Actions\Comments;

use App\Models\Comment;

class DeleteComment
{
    /**
     * Delete a comment. Its replies stay visible under a "[deleted]" placeholder.
     */
    public function handle(Comment $comment): void
    {
        $comment->delete();
    }
}
