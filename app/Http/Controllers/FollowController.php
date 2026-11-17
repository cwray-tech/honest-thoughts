<?php

namespace App\Http\Controllers;

use App\Actions\Follows\FollowAuthor;
use App\Actions\Follows\UnfollowAuthor;
use App\Models\User;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;

class FollowController extends Controller
{
    /**
     * Follow an author.
     */
    public function store(Request $request, User $user, FollowAuthor $followAuthor): RedirectResponse
    {
        $followAuthor->handle($request->user(), $user);

        return back();
    }

    /**
     * Stop following an author.
     */
    public function destroy(Request $request, User $user, UnfollowAuthor $unfollowAuthor): RedirectResponse
    {
        $unfollowAuthor->handle($request->user(), $user);

        return back();
    }
}
