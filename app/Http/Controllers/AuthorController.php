<?php

namespace App\Http\Controllers;

use App\Http\Resources\AuthorResource;
use App\Http\Resources\PostSummaryResource;
use App\Models\User;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Inertia\Inertia;
use Inertia\Response;

class AuthorController extends Controller
{
    /**
     * Show an author's public profile and stories.
     */
    public function show(Request $request, User $user): Response
    {
        return Inertia::render('authors/Show', [
            'author' => AuthorResource::make($user),
            'followersCount' => fn (): int => $user->followers()->count(),
            'follow' => fn (): ?array => $request->user()?->followStateFor($user),
            'posts' => Inertia::scroll(fn () => PostSummaryResource::collection(
                $user->posts()
                    ->visibleTo($request->user())
                    ->withCount(['reactions', 'comments' => fn (Builder $query) => $query->whereNull('hidden_at')])
                    ->paginate(12),
            )),
        ])->withViewData('openGraph', [
            'type' => 'profile',
            'title' => $user->name,
            'description' => Str::limit(Str::squish((string) $user->bio), 200) ?: "Stories by {$user->name} on ".config('app.name').'.',
        ]);
    }
}
