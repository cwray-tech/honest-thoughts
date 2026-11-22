<?php

namespace App\Http\Controllers\Write;

use App\Actions\Posts\PublishPost;
use App\Actions\Posts\UnpublishPost;
use App\Http\Controllers\Controller;
use App\Http\Requests\PublishPostRequest;
use App\Models\Post;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;

class PublishStoryController extends Controller
{
    /**
     * Publish a story.
     */
    public function store(PublishPostRequest $request, Post $post, PublishPost $publishPost): RedirectResponse
    {
        $post = $publishPost->handle(
            $post,
            $request->boolean('is_mature'),
            $request->boolean('comments_enabled', true),
            $request->string('share_quote')->squish()->toString() ?: null,
        );

        if (! $post->isPublished()) {
            Inertia::flash('toast', ['type' => 'info', 'message' => __('Your story is being held for review.')]);

            return to_route('dashboard');
        }

        Inertia::flash('toast', ['type' => 'success', 'message' => __('Your story is live.')]);

        return to_route('posts.show', [$post->author, $post]);
    }

    /**
     * Move a story back to drafts.
     */
    public function destroy(Post $post, UnpublishPost $unpublishPost): RedirectResponse
    {
        Gate::authorize('unpublish', $post);

        $unpublishPost->handle($post);

        Inertia::flash('toast', ['type' => 'success', 'message' => __('Story moved back to drafts.')]);

        return back();
    }
}
