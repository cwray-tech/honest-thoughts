<?php

namespace App\Contracts;

use App\Models\Post;
use App\Moderation\ModerationResult;

interface ContentModerator
{
    /**
     * Inspect a post that is about to be published.
     */
    public function moderate(Post $post): ModerationResult;
}
