<?php

namespace App\Actions\Follows;

use App\Models\Follow;
use App\Models\User;
use Illuminate\Validation\ValidationException;

class FollowAuthor
{
    /**
     * Follow an author. Following someone you already follow changes nothing.
     *
     * @throws ValidationException
     */
    public function handle(User $follower, User $author): Follow
    {
        if ($follower->is($author)) {
            throw ValidationException::withMessages(['author' => __('You cannot follow yourself.')]);
        }

        return Follow::firstOrCreate([
            'follower_id' => $follower->id,
            'author_id' => $author->id,
        ]);
    }
}
