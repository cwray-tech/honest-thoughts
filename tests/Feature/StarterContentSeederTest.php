<?php

use App\Enums\PostStatus;
use App\Models\Comment;
use App\Models\Post;
use App\Models\User;
use Database\Seeders\StarterContentSeeder;

test('the starter content seeder publishes readable stories under pen names', function () {
    $this->seed(StarterContentSeeder::class);

    $post = Post::published()->with('author')->firstOrFail();

    expect(Post::where('status', PostStatus::Published)->count())->toBeGreaterThan(10)
        ->and(Comment::count())->toBeGreaterThan(0)
        ->and($post->body_html)->not->toBeEmpty();

    $this->get(route('posts.show', ['user' => $post->author->username, 'post' => $post->slug]))
        ->assertOk();
});

test('the starter content seeder adds stories to an existing pen name and can run again', function () {
    $writer = User::factory()->create(['username' => 'quietfox', 'email' => 'test@example.com']);

    $this->seed(StarterContentSeeder::class);
    $counts = [Post::count(), Comment::count(), User::count()];

    $this->seed(StarterContentSeeder::class);

    expect($writer->posts()->count())->toBeGreaterThan(0)
        ->and($writer->fresh()->email)->toBe('test@example.com')
        ->and([Post::count(), Comment::count(), User::count()])->toBe($counts);
});
