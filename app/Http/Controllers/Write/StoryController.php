<?php

namespace App\Http\Controllers\Write;

use App\Actions\Posts\CreatePost;
use App\Actions\Posts\DeletePost;
use App\Actions\Posts\UpdatePost;
use App\Http\Controllers\Controller;
use App\Http\Requests\UpdatePostRequest;
use App\Http\Resources\DraftResource;
use App\Models\Post;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class StoryController extends Controller
{
    /**
     * List the author's drafts and published stories.
     */
    public function index(Request $request): Response
    {
        $stories = $request->user()->posts()->latest('updated_at')->get();

        return Inertia::render('write/Index', [
            'stories' => DraftResource::collection($stories),
        ]);
    }

    /**
     * Start a new draft and open it in the editor.
     */
    public function store(Request $request, CreatePost $createPost): RedirectResponse
    {
        $post = $createPost->handle($request->user());

        return to_route('write.edit', $post);
    }

    /**
     * Show the editor for a story.
     */
    public function edit(Post $post): Response
    {
        Gate::authorize('update', $post);

        return Inertia::render('write/Edit', [
            'story' => DraftResource::make($post),
        ]);
    }

    /**
     * Autosave the editor's latest changes.
     */
    public function update(UpdatePostRequest $request, Post $post, UpdatePost $updatePost): JsonResponse
    {
        $post = $updatePost->handle($post, $request->postAttributes());

        return response()->json([
            'slug' => $post->slug,
            'excerpt' => $post->excerpt,
            'saved_at' => $post->updated_at?->toIso8601String(),
        ]);
    }

    /**
     * Delete a story.
     */
    public function destroy(Post $post, DeletePost $deletePost): RedirectResponse
    {
        Gate::authorize('delete', $post);

        $deletePost->handle($post);

        Inertia::flash('toast', ['type' => 'success', 'message' => __('Story deleted.')]);

        return to_route('dashboard');
    }
}
