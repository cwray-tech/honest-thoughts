<?php

use App\Contracts\ContentModerator;
use App\Enums\PostStatus;
use App\Models\Post;
use App\Models\User;
use App\Moderation\ModerationResult;

function moderatorReturning(ModerationResult $result): void
{
    app()->instance(ContentModerator::class, new class($result) implements ContentModerator
    {
        public function __construct(private ModerationResult $result) {}

        public function moderate(Post $post): ModerationResult
        {
            return $this->result;
        }
    });
}

test('publishing makes the story public under its author', function () {
    $post = Post::factory()->create();

    $this->actingAs($post->author)
        ->post(route('write.publish', $post), ['is_mature' => true])
        ->assertRedirect(route('posts.show', [$post->author, $post]));

    expect($post->refresh())
        ->status->toBe(PostStatus::Published)
        ->is_mature->toBeTrue()
        ->published_at->not->toBeNull();
});

test('publishing requires a title and some writing', function (array $attributes, string $field, string $message) {
    $post = Post::factory()->blank()->create($attributes);

    $this->actingAs($post->author)
        ->post(route('write.publish', $post), ['is_mature' => false])
        ->assertSessionHasErrors([$field => $message]);

    expect($post->refresh()->status)->toBe(PostStatus::Draft);
})->with([
    'missing title' => [['excerpt' => 'Some words'], 'title', 'Give your story a title before publishing.'],
    'missing body' => [['title' => 'A title'], 'body', 'Write something before publishing.'],
]);

test('the moderator can force the mature label', function () {
    moderatorReturning(ModerationResult::mature());
    $post = Post::factory()->create();

    $this->actingAs($post->author)->post(route('write.publish', $post), ['is_mature' => false]);

    expect($post->refresh())
        ->status->toBe(PostStatus::Published)
        ->is_mature->toBeTrue();
});

test('the moderator can hold a story for review', function () {
    moderatorReturning(ModerationResult::holdForReview('Possible illegal content'));
    $post = Post::factory()->create();

    $this->actingAs($post->author)
        ->post(route('write.publish', $post), ['is_mature' => false])
        ->assertRedirect(route('dashboard'));

    expect($post->refresh())
        ->status->toBe(PostStatus::Hidden)
        ->hidden_reason->toBe('Possible illegal content');
});

test('authors cannot republish a story hidden by moderators', function () {
    $post = Post::factory()->hidden()->create();

    $this->actingAs($post->author)
        ->post(route('write.publish', $post), ['is_mature' => false])
        ->assertForbidden();

    expect($post->refresh()->status)->toBe(PostStatus::Hidden);
});

test('authors cannot publish another author\'s story', function () {
    $post = Post::factory()->create();

    $this->actingAs(User::factory()->create())
        ->post(route('write.publish', $post), ['is_mature' => false])
        ->assertForbidden();
});

test('unpublishing moves a story back to drafts', function () {
    $post = Post::factory()->published()->create();

    $this->actingAs($post->author)
        ->delete(route('write.unpublish', $post))
        ->assertRedirect();

    expect($post->refresh()->status)->toBe(PostStatus::Draft);
});
