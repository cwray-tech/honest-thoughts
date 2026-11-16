<?php

namespace App\Http\Controllers;

use App\Actions\Reports\ReportComment;
use App\Enums\ReportReason;
use App\Http\Requests\StoreCommentReportRequest;
use App\Models\Comment;
use Illuminate\Http\RedirectResponse;
use Inertia\Inertia;

class CommentReportController extends Controller
{
    /**
     * Report a comment to the moderators.
     */
    public function store(StoreCommentReportRequest $request, Comment $comment, ReportComment $reportComment): RedirectResponse
    {
        $reportComment->handle(
            $request->user(),
            $comment,
            $request->enum('reason', ReportReason::class),
            $request->validated('details'),
        );

        Inertia::flash('toast', ['type' => 'success', 'message' => __('Thanks. A moderator will review this comment.')]);

        return back();
    }
}
