<?php

namespace App\Http\Controllers;

use App\Actions\Comments\AddComment;
use App\Actions\Comments\DeleteComment;
use App\Http\Requests\StoreCommentRequest;
use App\Models\Comment;
use App\Models\Post;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;

class CommentController extends Controller
{
    /**
     * Post a comment or a reply.
     */
    public function store(StoreCommentRequest $request, Post $post, AddComment $addComment): RedirectResponse
    {
        $addComment->handle(
            $request->user(),
            $post,
            $request->string('body')->toString(),
            $request->replyTo(),
        );

        return back();
    }

    /**
     * Delete the reader's own comment.
     */
    public function destroy(Comment $comment, DeleteComment $deleteComment): RedirectResponse
    {
        Gate::authorize('delete', $comment);

        $deleteComment->handle($comment);

        Inertia::flash('toast', ['type' => 'success', 'message' => __('Comment deleted.')]);

        return back();
    }
}
