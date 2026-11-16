<?php

namespace App\Http\Controllers;

use App\Actions\Reports\ReportPost;
use App\Enums\ReportReason;
use App\Http\Requests\StoreReportRequest;
use App\Models\Post;
use Illuminate\Http\RedirectResponse;
use Inertia\Inertia;

class ReportController extends Controller
{
    /**
     * Report a story to the moderators.
     */
    public function store(StoreReportRequest $request, Post $post, ReportPost $reportPost): RedirectResponse
    {
        $reportPost->handle(
            $request->user(),
            $post,
            $request->enum('reason', ReportReason::class),
            $request->validated('details'),
        );

        Inertia::flash('toast', ['type' => 'success', 'message' => __('Thanks. A moderator will review this story.')]);

        return back();
    }
}
