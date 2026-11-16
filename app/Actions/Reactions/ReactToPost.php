<?php

namespace App\Actions\Reactions;

use App\Enums\ReactionType;
use App\Models\Post;
use App\Models\User;

class ReactToPost
{
    /**
     * Set the reader's single reaction to a post. Choosing their current reaction again removes it.
     */
    public function handle(User $reader, Post $post, ReactionType $type): ?ReactionType
    {
        $existing = $post->reactions()->where('user_id', $reader->id)->first();

        if ($existing?->type === $type) {
            $existing->delete();

            return null;
        }

        $post->reactions()->updateOrCreate(
            ['user_id' => $reader->id],
            ['type' => $type],
        );

        return $type;
    }
}
