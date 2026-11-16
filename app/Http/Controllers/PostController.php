<?php

namespace App\Http\Controllers;

use App\Enums\ReportReason;
use App\Http\Resources\AuthorResource;
use App\Http\Resources\PostResource;
use App\Models\Post;
use App\Models\User;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class PostController extends Controller
{
    /**
     * Show a story, or the mature content gate when the reader has not opted in.
     */
    public function show(Request $request, User $user, Post $post): Response
    {
        if (! Gate::allows('view', $post)) {
            abort(404);
        }

        $viewer = $request->user();
        $isAuthor = $viewer?->id === $post->user_id;

        if ($post->is_mature && ! $isAuthor && ! $viewer?->canViewMatureContent()) {
            return Inertia::render('posts/MatureGate', [
                'author' => AuthorResource::make($user),
            ]);
        }

        return Inertia::render('posts/Show', [
            'post' => PostResource::make($post->setRelation('author', $user)),
            'isAuthor' => $isAuthor,
            'canReport' => $viewer !== null && Gate::allows('report', $post),
            'reportReasons' => collect(ReportReason::cases())->map(fn (ReportReason $reason): array => [
                'value' => $reason->value,
                'label' => $reason->label(),
            ]),
        ]);
    }
}
