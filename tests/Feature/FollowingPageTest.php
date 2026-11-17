<?php

use App\Models\Follow;
use App\Models\Post;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;

test('the following page lists stories the reader can see from followed authors only', function () {
    $reader = User::factory()->create();
    $followed = User::factory()->create();
    Follow::factory()->create(['follower_id' => $reader->id, 'author_id' => $followed->id]);

    $visible = Post::factory()->published()->for($followed, 'author')->create();
    Post::factory()->for($followed, 'author')->create();
    Post::factory()->hidden()->for($followed, 'author')->create();
    Post::factory()->published()->mature()->for($followed, 'author')->create();
    Post::factory()->published()->create();

    $this->actingAs($reader)
        ->get(route('following'))
        ->assertInertia(fn (Assert $page) => $page
            ->component('Following')
            ->where('tab', 'stories')
            ->has('stories.data', 1)
            ->where('stories.data.0.id', $visible->id));
});

test('the authors tab lists followed authors with their notification setting', function () {
    $reader = User::factory()->create();
    $author = User::factory()->create();
    Follow::factory()->notifying()->create(['follower_id' => $reader->id, 'author_id' => $author->id]);

    $this->actingAs($reader)
        ->get(route('following', ['tab' => 'authors']))
        ->assertInertia(fn (Assert $page) => $page
            ->where('tab', 'authors')
            ->has('authors', 1)
            ->where('authors.0.username', $author->username)
            ->where('authors.0.follow', ['following' => true, 'notify' => true])
            ->missing('authors.0.email'));
});

test('guests must sign in to see the following page', function () {
    $this->get(route('following'))->assertRedirect(route('login'));
});
