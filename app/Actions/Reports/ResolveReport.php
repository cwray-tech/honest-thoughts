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
     * Resolve a report. Acting on the post closes every open report against it.
     */
    public function handle(Report $report, User $moderator, ReportResolution $resolution): Report
    {
        return DB::transaction(function () use ($report, $moderator, $resolution): Report {
            $post = $report->post;

            match ($resolution) {
                ReportResolution::Dismiss => null,
                ReportResolution::HidePost => $post->update([
                    'status' => PostStatus::Hidden,
                    'hidden_at' => now(),
                    'hidden_reason' => $report->reason->label(),
                ]),
                ReportResolution::MarkMature => $post->update(['is_mature' => true]),
            };

            $resolved = [
                'status' => $resolution === ReportResolution::Dismiss ? ReportStatus::Dismissed : ReportStatus::Actioned,
                'resolved_by' => $moderator->id,
                'resolved_at' => now(),
            ];

            if ($resolution === ReportResolution::Dismiss) {
                $report->update($resolved);
            } else {
                $post->reports()->open()->update($resolved);
            }

            return $report->refresh();
        });
    }
}
