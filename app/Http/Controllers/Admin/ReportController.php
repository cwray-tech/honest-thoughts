<?php

namespace App\Http\Controllers\Admin;

use App\Actions\Reports\ResolveReport;
use App\Enums\ReportResolution;
use App\Http\Controllers\Controller;
use App\Http\Requests\Admin\ResolveReportRequest;
use App\Models\Report;
use Illuminate\Http\RedirectResponse;
use Inertia\Inertia;
use Inertia\Response;

class ReportController extends Controller
{
    /**
     * Show the queue of open reports.
     */
    public function index(): Response
    {
        $reports = Report::open()
            ->with(['post.author', 'comment.author'])
            ->oldest()
            ->paginate(25)
            ->through(fn (Report $report): array => [
                'id' => $report->id,
                'reason' => $report->reason->label(),
                'details' => $report->details,
                'created_at' => $report->created_at?->toIso8601String(),
                'comment' => $report->comment === null ? null : [
                    'id' => $report->comment->id,
                    'body' => $report->comment->body,
                    'is_removed' => $report->comment->isRemoved(),
                    'author' => [
                        'username' => $report->comment->author->username,
                        'name' => $report->comment->author->name,
                    ],
                ],
                'post' => [
                    'id' => $report->post->id,
                    'title' => $report->post->title,
                    'slug' => $report->post->slug,
                    'excerpt' => $report->post->excerpt,
                    'is_mature' => $report->post->is_mature,
                    'status' => $report->post->status,
                    'is_deleted' => $report->post->trashed(),
                    'author' => [
                        'username' => $report->post->author->username,
                        'name' => $report->post->author->name,
                    ],
                ],
            ]);

        return Inertia::render('admin/Reports', [
            'reports' => $reports,
        ]);
    }

    /**
     * Resolve a report.
     */
    public function update(ResolveReportRequest $request, Report $report, ResolveReport $resolveReport): RedirectResponse
    {
        $resolveReport->handle(
            $report,
            $request->user(),
            $request->enum('resolution', ReportResolution::class),
        );

        Inertia::flash('toast', ['type' => 'success', 'message' => __('Report resolved.')]);

        return back();
    }
}
