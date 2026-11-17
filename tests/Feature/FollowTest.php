<?php

use App\Models\Follow;
use App\Models\Post;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;

test('a reader can follow and unfollow an author', function () {
    $reader = User::factory()->create();
    $author = User::factory()->create();

    $this->actingAs($reader)
        ->post(route('authors.follow.store', $author))
        ->assertRedirect();
    $this->actingAs($reader)->post(route('authors.follow.store', $author));

    expect(Follow::sole())
        ->follower_id->toBe($reader->id)
        ->author_id->toBe($author->id)
        ->notify->toBeFalse();

    $this->actingAs($reader)
        ->delete(route('authors.follow.destroy', $author))
        ->assertRedirect();

    expect(Follow::count())->toBe(0);
});

test('a reader cannot follow themselves', function () {
    $reader = User::factory()->create();

    $this->actingAs($reader)
        ->post(route('authors.follow.store', $reader))
        ->assertSessionHasErrors('author');

    expect(Follow::count())->toBe(0);
});

test('guests must sign in to follow', function () {
    $author = User::factory()->create();

    $this->post(route('authors.follow.store', $author))->assertRedirect(route('login'));
});

test('the bell turns publish notifications on and off, following the author if needed', function () {
    $reader = User::factory()->create();
    $author = User::factory()->create();

    $this->actingAs($reader)
        ->put(route('authors.follow.notifications.update', $author), ['notify' => true])
        ->assertRedirect();

    expect(Follow::sole()->notify)->toBeTrue();

    $this->actingAs($reader)->put(route('authors.follow.notifications.update', $author), ['notify' => false]);

    expect(Follow::sole()->notify)->toBeFalse();

    $this->actingAs($reader)
        ->put(route('authors.follow.notifications.update', $author), [])
        ->assertSessionHasErrors('notify');
});

test('an author profile shows the follower count and the reader’s follow state without revealing followers', function () {
    $author = User::factory()->create();
    $reader = User::factory()->create();
    $otherFollower = User::factory()->create(['email' => 'secret-follower@example.com']);
    Follow::factory()->notifying()->create(['follower_id' => $reader->id, 'author_id' => $author->id]);
    Follow::factory()->create(['follower_id' => $otherFollower->id, 'author_id' => $author->id]);

    $this->actingAs($reader)
        ->get(route('authors.show', $author))
        ->assertInertia(fn (Assert $page) => $page
            ->where('followersCount', 2)
            ->where('follow', ['following' => true, 'notify' => true]))
        ->assertDontSee('secret-follower@example.com')
        ->assertDontSee($otherFollower->username);

    $this->actingAs($author)
        ->get(route('authors.show', $author))
        ->assertInertia(fn (Assert $page) => $page->where('follow', null));

    $this->get(route('authors.show', $author))
        ->assertInertia(fn (Assert $page) => $page->where('follow', null));
});

test('a story page shows whether the reader follows its author', function () {
    $post = Post::factory()->published()->create();
    $reader = User::factory()->create();

    $this->actingAs($reader)
        ->get(route('posts.show', [$post->author, $post]))
        ->assertInertia(fn (Assert $page) => $page->where('follow', ['following' => false, 'notify' => false]));
});
