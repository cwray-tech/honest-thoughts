<?php

namespace App\Policies;

use App\Models\Comment;
use App\Models\User;

class CommentPolicy
{
    /**
     * Determine whether the user can delete the comment.
     */
    public function delete(User $user, Comment $comment): bool
    {
        return $user->id === $comment->user_id;
    }

    /**
     * Determine whether the user can report the comment.
     */
    public function report(User $user, Comment $comment): bool
    {
        return $user->id !== $comment->user_id
            && ! $comment->isRemoved()
            && $comment->post->isPublished()
            && $comment->post->isReadableBy($user);
    }
}
