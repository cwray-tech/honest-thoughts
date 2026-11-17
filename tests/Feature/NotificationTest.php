<?php

use App\Models\Post;
use App\Models\User;
use App\Notifications\StoryPublished;
use Inertia\Testing\AssertableInertia as Assert;

test('readers see their own notifications and the unread count', function () {
    $reader = User::factory()->create();
    $post = Post::factory()->published()->create();
    $reader->notify(new StoryPublished($post));
    User::factory()->create()->notify(new StoryPublished($post));

    $this->actingAs($reader)
        ->get(route('notifications.index'))
        ->assertInertia(fn (Assert $page) => $page
            ->component('Notifications')
            ->where('notifications.unread_count', 1)
            ->has('inbox.data', 1)
            ->where('inbox.data.0.data.title', $post->title)
            ->where('inbox.data.0.read_at', null));
});

test('the recent notifications are only loaded when asked for', function () {
    $reader = User::factory()->create();
    $reader->notify(new StoryPublished(Post::factory()->published()->create()));

    $this->actingAs($reader)
        ->get(route('home'))
        ->assertInertia(fn (Assert $page) => $page
            ->where('notifications.unread_count', 1)
            ->missing('notifications.recent')
            ->reloadOnly('notifications', fn (Assert $reload) => $reload
                ->has('notifications.recent', 1)));
});

test('opening a notification marks it read and goes to the story', function () {
    $reader = User::factory()->create();
    $post = Post::factory()->published()->create();
    $reader->notify(new StoryPublished($post));
    $notification = $reader->notifications()->sole();

    $this->actingAs($reader)
        ->post(route('notifications.read', $notification->id))
        ->assertRedirect(route('posts.show', [$post->author, $post]));

    expect($notification->refresh()->read_at)->not->toBeNull();
});

test('readers cannot open someone else’s notification', function () {
    $owner = User::factory()->create();
    $owner->notify(new StoryPublished(Post::factory()->published()->create()));

    $this->actingAs(User::factory()->create())
        ->post(route('notifications.read', $owner->notifications()->sole()->id))
        ->assertNotFound();
});

test('readers can mark all notifications read', function () {
    $reader = User::factory()->create();
    $reader->notify(new StoryPublished(Post::factory()->published()->create()));
    $reader->notify(new StoryPublished(Post::factory()->published()->create()));

    $this->actingAs($reader)
        ->post(route('notifications.read-all'))
        ->assertRedirect();

    expect($reader->unreadNotifications()->count())->toBe(0);
});
