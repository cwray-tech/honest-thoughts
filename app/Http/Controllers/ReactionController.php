<?php

namespace App\Http\Controllers;

use App\Actions\Reactions\ReactToPost;
use App\Enums\ReactionType;
use App\Http\Requests\ReactRequest;
use App\Models\Post;
use Illuminate\Http\RedirectResponse;

class ReactionController extends Controller
{
    /**
     * Set, switch or clear the reader's reaction to a post.
     */
    public function update(ReactRequest $request, Post $post, ReactToPost $reactToPost): RedirectResponse
    {
        $reactToPost->handle($request->user(), $post, $request->enum('type', ReactionType::class));

        return back();
    }
}
