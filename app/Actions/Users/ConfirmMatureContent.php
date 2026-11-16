<?php

namespace App\Actions\Users;

use App\Models\User;

class ConfirmMatureContent
{
    /**
     * Record that the user confirmed they are an adult and want to see mature posts.
     */
    public function handle(User $user): void
    {
        $user->forceFill(['mature_content_confirmed_at' => now()])->save();
    }
}
