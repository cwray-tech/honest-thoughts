<?php

namespace App\Http\Controllers;

use App\Http\Resources\NotificationResource;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

class NotificationController extends Controller
{
    /**
     * List the reader's notifications, newest first.
     */
    public function index(Request $request): Response
    {
        return Inertia::render('Notifications', [
            'inbox' => Inertia::scroll(fn () => NotificationResource::collection(
                $request->user()->notifications()->paginate(20),
            )),
        ]);
    }

    /**
     * Mark a notification as read and open the story it is about.
     */
    public function read(Request $request, string $notification): RedirectResponse
    {
        $notification = $request->user()->notifications()->findOrFail($notification);
        $notification->markAsRead();

        /** @var array{slug: string, author: array{username: string}} $data */
        $data = $notification->data;

        return redirect()->route('posts.show', ['user' => $data['author']['username'], 'post' => $data['slug']]);
    }

    /**
     * Mark every notification as read.
     */
    public function readAll(Request $request): RedirectResponse
    {
        $request->user()->unreadNotifications()->update(['read_at' => now()]);

        return back();
    }
}
