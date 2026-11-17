<?php

use App\Contracts\ContentModerator;
use App\Models\Follow;
use App\Models\Post;
use App\Models\User;
use App\Moderation\ModerationResult;
use App\Notifications\StoryPublished;
use Illuminate\Support\Facades\Notification;

beforeEach(function () {
    Notification::fake();
});

function publishAs(User $author, Post $post, bool $isMature = false): void
{
    test()->actingAs($author)->post(route('write.publish', $post), ['is_mature' => $isMature]);
}

test('publishing a story notifies only followers who turned the bell on', function () {
    $post = Post::factory()->create();
    $subscriber = User::factory()->create();
    $follower = User::factory()->create();
    Follow::factory()->notifying()->create(['follower_id' => $subscriber->id, 'author_id' => $post->user_id]);
    Follow::factory()->create(['follower_id' => $follower->id, 'author_id' => $post->user_id]);

    publishAs($post->author, $post);

    Notification::assertSentTo($subscriber, StoryPublished::class, fn (StoryPublished $notification): bool => $notification->post->is($post));
    Notification::assertNotSentTo([$follower, $post->author], StoryPublished::class);
});

test('republishing a story does not notify again', function () {
    $post = Post::factory()->published()->create();
    $subscriber = User::factory()->create();
    Follow::factory()->notifying()->create(['follower_id' => $subscriber->id, 'author_id' => $post->user_id]);

    $this->actingAs($post->author)->post(route('write.unpublish', $post));
    publishAs($post->author, $post);

    Notification::assertNothingSent();
});

test('a story held for review does not notify anyone', function () {
    app()->instance(ContentModerator::class, new class implements ContentModerator
    {
        public function moderate(Post $post): ModerationResult
        {
            return ModerationResult::holdForReview('Possible illegal content');
        }
    });
    $post = Post::factory()->create();
    Follow::factory()->notifying()->create(['author_id' => $post->user_id]);

    publishAs($post->author, $post);

    Notification::assertNothingSent();
});

test('a mature story only notifies subscribers who opted in to mature content', function () {
    $post = Post::factory()->create();
    $adult = User::factory()->matureContentConfirmed()->create();
    $reader = User::factory()->create();
    Follow::factory()->notifying()->create(['follower_id' => $adult->id, 'author_id' => $post->user_id]);
    Follow::factory()->notifying()->create(['follower_id' => $reader->id, 'author_id' => $post->user_id]);

    publishAs($post->author, $post, isMature: true);

    Notification::assertSentTo($adult, StoryPublished::class);
    Notification::assertNotSentTo($reader, StoryPublished::class);
});

test('the notification stores only public story and pen name details', function () {
    $author = User::factory()->create(['email' => 'private@example.com']);
    $post = Post::factory()->published()->for($author, 'author')->create();

    $data = (new StoryPublished($post))->toArray(User::factory()->create());

    expect($data)->toBe([
        'post_id' => $post->id,
        'title' => $post->title,
        'excerpt' => $post->excerpt,
        'slug' => $post->slug,
        'author' => ['name' => $author->name, 'username' => $author->username],
    ]);
});
