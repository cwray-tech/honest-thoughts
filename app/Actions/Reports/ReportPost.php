<?php

namespace App\Actions\Reports;

use App\Enums\ReportReason;
use App\Models\Post;
use App\Models\Report;
use App\Models\User;

class ReportPost
{
    /**
     * File a report against a post. A reader can only report a given post once.
     */
    public function handle(User $reporter, Post $post, ReportReason $reason, ?string $details = null): Report
    {
        return Report::firstOrCreate(
            ['post_id' => $post->id, 'comment_id' => null, 'reporter_id' => $reporter->id],
            ['reason' => $reason, 'details' => $details],
        );
    }
}
