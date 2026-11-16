<?php

namespace App\Actions\Reports;

use App\Enums\ReportReason;
use App\Models\Comment;
use App\Models\Report;
use App\Models\User;

class ReportComment
{
    /**
     * File a report against a comment. A reader can only report a given comment once.
     */
    public function handle(User $reporter, Comment $comment, ReportReason $reason, ?string $details = null): Report
    {
        return Report::firstOrCreate(
            ['comment_id' => $comment->id, 'reporter_id' => $reporter->id],
            ['post_id' => $comment->post_id, 'reason' => $reason, 'details' => $details],
        );
    }
}
