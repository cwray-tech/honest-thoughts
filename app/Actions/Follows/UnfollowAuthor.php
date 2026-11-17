<?php

namespace App\Actions\Follows;

use App\Models\Follow;
use App\Models\User;

class UnfollowAuthor
{
    /**
     * Stop following an author, which also stops their publish notifications.
     */
    public function handle(User $follower, User $author): void
    {
        Follow::where('follower_id', $follower->id)
            ->where('author_id', $author->id)
            ->delete();
    }
}
