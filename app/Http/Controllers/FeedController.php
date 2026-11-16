<?php

namespace App\Http\Controllers;

use App\Http\Resources\PostSummaryResource;
use App\Models\Post;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

class FeedController extends Controller
{
    /**
     * Show the latest published stories the visitor is allowed to see.
     */
    public function __invoke(Request $request): Response
    {
        return Inertia::render('Feed', [
            'posts' => Inertia::scroll(fn () => PostSummaryResource::collection(
                Post::visibleTo($request->user())
                    ->with('author')
                    ->withCount(['reactions', 'comments' => fn (Builder $query) => $query->whereNull('hidden_at')])
                    ->paginate(12),
            )),
        ]);
    }
}
