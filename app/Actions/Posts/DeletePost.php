<?php

namespace App\Actions\Posts;

use App\Models\Post;

class DeletePost
{
    /**
     * Delete a post. It is soft deleted so open reports keep their evidence.
     */
    public function handle(Post $post): void
    {
        $post->delete();
    }
}
