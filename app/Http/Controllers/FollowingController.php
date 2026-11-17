<?php

namespace App\Http\Controllers;

use App\Http\Resources\AuthorResource;
use App\Http\Resources\PostSummaryResource;
use App\Models\Follow;
use App\Models\Post;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

class FollowingController extends Controller
{
    /**
     * Show the latest stories from followed authors, and the authors themselves.
     */
    public function __invoke(Request $request): Response
    {
        $reader = $request->user();

        return Inertia::render('Following', [
            'tab' => $request->query('tab') === 'authors' ? 'authors' : 'stories',
            'stories' => Inertia::scroll(fn () => PostSummaryResource::collection(
                Post::visibleTo($reader)
                    ->whereIn('user_id', $reader->following()->select('users.id'))
                    ->with('author')
                    ->withCount(['reactions', 'comments' => fn (Builder $query) => $query->whereNull('hidden_at')])
                    ->paginate(12),
            )),
            'authors' => fn () => Follow::where('follower_id', $reader->id)
                ->with('author')
                ->latest()
                ->get()
                ->map(fn (Follow $follow): array => [
                    ...AuthorResource::make($follow->author)->resolve($request),
                    'follow' => ['following' => true, 'notify' => $follow->notify],
                ]),
        ]);
    }
}
