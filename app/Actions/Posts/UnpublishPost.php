<?php

namespace App\Actions\Posts;

use App\Enums\PostStatus;
use App\Models\Post;

class UnpublishPost
{
    /**
     * Move a published post back to the author's drafts.
     */
    public function handle(Post $post): Post
    {
        $post->update(['status' => PostStatus::Draft]);

        return $post;
    }
}
