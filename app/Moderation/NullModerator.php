<?php

namespace App\Moderation;

use App\Contracts\ContentModerator;
use App\Models\Post;

/**
 * Trusts the author's own mature label. Reader reports are the moderation signal in the MVP.
 */
class NullModerator implements ContentModerator
{
    public function moderate(Post $post): ModerationResult
    {
        return ModerationResult::approved();
    }
}
