<?php

namespace App\Actions\Reports;

use App\Enums\PostStatus;
use App\Enums\ReportResolution;
use App\Enums\ReportStatus;
use App\Models\Report;
use App\Models\User;
use Illuminate\Support\Facades\DB;

class ResolveReport
{
    /**
     * Resolve a report.
     *
     * Hiding a post closes every open report on it, including reports about its comments.
     * Marking a post mature closes the open reports about the post itself.
     * Removing a comment closes every open report about that comment.
     */
    public function handle(Report $report, User $moderator, ReportResolution $resolution): Report
    {
        return DB::transaction(function () use ($report, $moderator, $resolution): Report {
            $post = $report->post;
            $comment = $report->comment;

            $resolved = [
                'status' => $resolution === ReportResolution::Dismiss ? ReportStatus::Dismissed : ReportStatus::Actioned,
                'resolved_by' => $moderator->id,
                'resolved_at' => now(),
            ];

            match ($resolution) {
                ReportResolution::Dismiss => $report->update($resolved),
                ReportResolution::HidePost => tap($post->update([
                    'status' => PostStatus::Hidden,
                    'hidden_at' => now(),
                    'hidden_reason' => $report->reason->label(),
                ]), fn () => $post->reports()->open()->update($resolved)),
                ReportResolution::MarkMature => tap(
                    $post->update(['is_mature' => true]),
                    fn () => $post->reports()->open()->whereNull('comment_id')->update($resolved),
                ),
                ReportResolution::RemoveComment => tap($comment?->update([
                    'hidden_at' => now(),
                    'hidden_reason' => $report->reason->label(),
                ]), fn () => $comment?->reports()->open()->update($resolved)),
            };

            return $report->refresh();
        });
    }
}
