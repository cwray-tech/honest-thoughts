<?php

namespace App\Actions\Users;

use App\Models\User;

class UpdateUserProfile
{
    /**
     * Update the user's public pen name, username and bio, and their private email address.
     */
    public function handle(User $user, string $name, string $username, ?string $bio, string $email): User
    {
        $user->fill([
            'name' => $name,
            'username' => $username,
            'bio' => $bio,
            'email' => $email,
        ]);

        if ($user->isDirty('email')) {
            $user->email_verified_at = null;
        }

        $user->save();

        return $user;
    }
}
