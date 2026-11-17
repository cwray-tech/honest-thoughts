<?php

namespace App\Http\Controllers;

use App\Actions\Follows\SetFollowNotifications;
use App\Http\Requests\UpdateFollowNotificationsRequest;
use App\Models\User;
use Illuminate\Http\RedirectResponse;

class FollowNotificationController extends Controller
{
    /**
     * Turn notifications about an author's new stories on or off.
     */
    public function update(UpdateFollowNotificationsRequest $request, User $user, SetFollowNotifications $setFollowNotifications): RedirectResponse
    {
        $setFollowNotifications->handle($request->user(), $user, $request->boolean('notify'));

        return back();
    }
}
