<?php

use App\Enums\ReactionType;
use App\Models\Post;
use App\Models\Reaction;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;

test('a reader can react to a story', function () {
    $post = Post::factory()->published()->create();
    $reader = User::factory()->create();

    $this->actingAs($reader)
        ->put(route('posts.reaction.update', $post), ['type' => 'love'])
        ->assertRedirect();

    expect($post->reactions()->sole())
        ->user_id->toBe($reader->id)
        ->type->toBe(ReactionType::Love);
});

test('choosing another reaction switches it instead of adding a second one', function () {
    $reaction = Reaction::factory()->create(['type' => ReactionType::Love]);

    $this->actingAs($reaction->user)
        ->put(route('posts.reaction.update', $reaction->post), ['type' => 'sad']);

    expect($reaction->post->reactions()->sole()->type)->toBe(ReactionType::Sad);
});

test('choosing the same reaction again removes it', function () {
    $reaction = Reaction::factory()->create(['type' => ReactionType::Love]);

    $this->actingAs($reaction->user)
        ->put(route('posts.reaction.update', $reaction->post), ['type' => 'love']);

    expect($reaction->post->reactions()->exists())->toBeFalse();
});

test('rejects an unknown reaction', function () {
    $post = Post::factory()->published()->create();

    $this->actingAs(User::factory()->create())
        ->put(route('posts.reaction.update', $post), ['type' => 'meh'])
        ->assertSessionHasErrors('type');

    expect($post->reactions()->exists())->toBeFalse();
});

test('guests are redirected to login', function () {
    $post = Post::factory()->published()->create();

    $this->put(route('posts.reaction.update', $post), ['type' => 'love'])
        ->assertRedirect(route('login'));
});

test('readers cannot react to stories they cannot read', function (string $state, bool $confirmedAdult) {
    $post = Post::factory()->{$state}()->create();
    $reader = User::factory()->state(['mature_content_confirmed_at' => $confirmedAdult ? now() : null])->create();

    $this->actingAs($reader)
        ->put(route('posts.reaction.update', $post), ['type' => 'love'])
        ->assertForbidden();

    expect($post->reactions()->exists())->toBeFalse();
})->with([
    'mature without opt-in' => ['mature', false],
    'draft' => ['blank', true],
    'hidden' => ['hidden', true],
]);

test('the story page shows reaction counts and the reader\'s own reaction', function () {
    $post = Post::factory()->published()->create();
    $reader = User::factory()->create();
    Reaction::factory(2)->for($post)->create(['type' => ReactionType::Love]);
    Reaction::factory()->for($post)->for($reader)->create(['type' => ReactionType::Funny]);

    $this->actingAs($reader)
        ->get(route('posts.show', [$post->author, $post]))
        ->assertInertia(fn (Assert $page) => $page
            ->where('reactions.counts', ['funny' => 1, 'love' => 2])
            ->where('reactions.mine', 'funny')
            ->where('canReact', true));
});
