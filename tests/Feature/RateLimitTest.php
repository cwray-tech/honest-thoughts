<?php

use App\Models\Comment;
use App\Models\Post;
use App\Models\User;

beforeEach(fn () => $this->freezeTime());

test('autosaving a story does not use up the limits of other features', function () {
    $author = User::factory()->create();
    $draft = Post::factory()->for($author, 'author')->create();
    $story = Post::factory()->published()->create();
    $comment = Comment::factory()->create();

    $this->actingAs($author);

    foreach (range(1, 35) as $save) {
        $this->patchJson(route('write.update', $draft), ['title' => "Draft {$save}"])->assertOk();
    }

    $this->post(route('posts.comments.store', $story), ['body' => 'Hello'])->assertRedirect();
    $this->post(route('comments.reports.store', $comment), ['reason' => 'spam'])->assertRedirect();
    $this->post(route('authors.follow.store', $story->author))->assertRedirect();
    $this->put(route('user-password.update'))->assertRedirect();
});

test('story and comment reports share one limit', function () {
    $reader = User::factory()->create();
    $comment = Comment::factory()->create();

    $this->actingAs($reader);

    foreach (range(1, 5) as $attempt) {
        $this->post(route('posts.reports.store', $comment->post), ['reason' => 'spam'])->assertRedirect();
        $this->post(route('comments.reports.store', $comment), ['reason' => 'spam'])->assertRedirect();
    }

    $this->post(route('comments.reports.store', $comment), ['reason' => 'spam'])->assertTooManyRequests();
});

test('readers can post ten comments a minute', function () {
    $post = Post::factory()->published()->create();

    $this->actingAs(User::factory()->create());

    foreach (range(1, 10) as $attempt) {
        $this->post(route('posts.comments.store', $post), ['body' => 'Hello'])->assertRedirect();
    }

    $this->post(route('posts.comments.store', $post), ['body' => 'Hello'])->assertTooManyRequests();
    expect($post->comments()->count())->toBe(10);

    $this->travel(61)->seconds();
    $this->post(route('posts.comments.store', $post), ['body' => 'Hello'])->assertRedirect();
});
