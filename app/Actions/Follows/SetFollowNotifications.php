<?php

namespace App\Actions\Follows;

use App\Models\Follow;
use App\Models\User;
use Illuminate\Validation\ValidationException;

class SetFollowNotifications
{
    public function __construct(private FollowAuthor $followAuthor) {}

    /**
     * Turn publish notifications for an author on or off. Turning them on follows the author.
     *
     * @throws ValidationException
     */
    public function handle(User $follower, User $author, bool $notify): Follow
    {
        $follow = $this->followAuthor->handle($follower, $author);
        $follow->update(['notify' => $notify]);

        return $follow;
    }
}
