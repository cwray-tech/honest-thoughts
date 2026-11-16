<?php

use App\Enums\ReportStatus;
use App\Models\Comment;
use App\Models\Post;
use App\Models\Report;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;

describe('posting comments', function () {
    test('a reader can comment on a story', function () {
        $post = Post::factory()->published()->create();
        $reader = User::factory()->create();

        $this->actingAs($reader)
            ->post(route('posts.comments.store', $post), ['body' => '  Beautifully put.  '])
            ->assertSessionHasNoErrors()
            ->assertRedirect();

        expect($post->comments()->sole())
            ->user_id->toBe($reader->id)
            ->parent_id->toBeNull()
            ->body->toBe('Beautifully put.');
    });

    test('a reply to a reply joins the top-level thread', function () {
        $thread = Comment::factory()->create();
        $reply = Comment::factory()->replyTo($thread)->create();

        $this->actingAs(User::factory()->create())
            ->post(route('posts.comments.store', $thread->post), ['body' => '@someone agreed', 'reply_to' => $reply->id])
            ->assertSessionHasNoErrors();

        expect(Comment::latest('id')->first()->parent_id)->toBe($thread->id);
    });

    test('rejects replying to a comment from another story', function () {
        $post = Post::factory()->published()->create();
        $elsewhere = Comment::factory()->create();

        $this->actingAs(User::factory()->create())
            ->post(route('posts.comments.store', $post), ['body' => 'Hi', 'reply_to' => $elsewhere->id])
            ->assertSessionHasErrors(['reply_to' => 'That comment is no longer available.']);

        expect($post->comments()->exists())->toBeFalse();
    });

    test('rejects empty and overly long comments', function (string $body, string $message) {
        $post = Post::factory()->published()->create();

        $this->actingAs(User::factory()->create())
            ->post(route('posts.comments.store', $post), ['body' => $body])
            ->assertSessionHasErrors(['body' => $message]);
    })->with([
        'empty' => ['', 'Write something before posting.'],
        'too long' => [str_repeat('a', 2001), 'The body field must not be greater than 2000 characters.'],
    ]);

    test('readers cannot comment where comments are not allowed', function (Closure $makePost) {
        $post = $makePost();

        $this->actingAs(User::factory()->create())
            ->post(route('posts.comments.store', $post), ['body' => 'Hello'])
            ->assertForbidden();

        expect(Comment::count())->toBe(0);
    })->with([
        'comments turned off' => [fn () => Post::factory()->published()->create(['comments_enabled' => false])],
        'draft' => [fn () => Post::factory()->create()],
        'mature without opt-in' => [fn () => Post::factory()->published()->mature()->create()],
    ]);

    test('guests are redirected to login', function () {
        $post = Post::factory()->published()->create();

        $this->post(route('posts.comments.store', $post), ['body' => 'Hello'])
            ->assertRedirect(route('login'));
    });
});

describe('deleting comments', function () {
    test('commenters can delete their own comment', function () {
        $comment = Comment::factory()->create();

        $this->actingAs($comment->author)
            ->delete(route('comments.destroy', $comment))
            ->assertRedirect();

        expect($comment->refresh()->trashed())->toBeTrue();
    });

    test('readers cannot delete someone else\'s comment', function () {
        $comment = Comment::factory()->create();

        $this->actingAs(User::factory()->create())
            ->delete(route('comments.destroy', $comment))
            ->assertForbidden();

        expect($comment->refresh()->trashed())->toBeFalse();
    });
});

describe('story page', function () {
    test('shows threads with their replies under pen names only', function () {
        $thread = Comment::factory()->create();
        $reply = Comment::factory()->replyTo($thread)->for($thread->post->author, 'author')->create();

        $this->get(route('posts.show', [$thread->post->author, $thread->post]))
            ->assertInertia(fn (Assert $page) => $page
                ->where('commentsCount', 2)
                ->has('comments.data', 1)
                ->where('comments.data.0.author.username', $thread->author->username)
                ->where('comments.data.0.replies.0.id', $reply->id)
                ->where('comments.data.0.replies.0.is_post_author', true)
                ->where('comments.data.0.can_delete', false))
            ->assertDontSee($thread->author->email);
    });

    test('a deleted comment with replies stays as a placeholder without its author', function () {
        $thread = Comment::factory()->create(['body' => 'Regrettable words']);
        Comment::factory()->replyTo($thread)->create();
        $thread->delete();

        $this->get(route('posts.show', [$thread->post->author, $thread->post]))
            ->assertInertia(fn (Assert $page) => $page
                ->where('comments.data.0.is_removed', true)
                ->where('comments.data.0.body', null)
                ->where('comments.data.0.author', null)
                ->has('comments.data.0.replies', 1))
            ->assertDontSee('Regrettable words');
    });

    test('a deleted comment without replies disappears', function () {
        $comment = Comment::factory()->create();
        $comment->delete();

        $this->get(route('posts.show', [$comment->post->author, $comment->post]))
            ->assertInertia(fn (Assert $page) => $page->has('comments.data', 0));
    });

    test('responses can be turned off when publishing', function () {
        $post = Post::factory()->create();

        $this->actingAs($post->author)
            ->post(route('write.publish', $post), ['is_mature' => false, 'comments_enabled' => false]);

        expect($post->refresh()->comments_enabled)->toBeFalse();
    });
});

describe('reporting comments', function () {
    test('stores the report against the comment and its story', function () {
        $comment = Comment::factory()->create();
        $reader = User::factory()->create();

        $this->actingAs($reader)
            ->post(route('comments.reports.store', $comment), ['reason' => 'harassment'])
            ->assertSessionHasNoErrors();

        expect(Report::sole())
            ->comment_id->toBe($comment->id)
            ->post_id->toBe($comment->post_id)
            ->reporter_id->toBe($reader->id);
    });

    test('a reader can report a story and a comment on it separately', function () {
        $comment = Comment::factory()->create();
        $reader = User::factory()->create();

        $this->actingAs($reader)->post(route('posts.reports.store', $comment->post), ['reason' => 'spam']);
        $this->actingAs($reader)
            ->post(route('comments.reports.store', $comment), ['reason' => 'spam'])
            ->assertSessionHasNoErrors();

        expect(Report::count())->toBe(2);
    });

    test('rejects a second report of the same comment', function () {
        $comment = Comment::factory()->create();
        $reader = User::factory()->create();
        Report::factory()->for($comment->post)->for($reader, 'reporter')->create(['comment_id' => $comment->id]);

        $this->actingAs($reader)
            ->post(route('comments.reports.store', $comment), ['reason' => 'spam'])
            ->assertSessionHasErrors(['reason' => 'You have already reported this comment.']);
    });

    test('commenters cannot report their own comment', function () {
        $comment = Comment::factory()->create();

        $this->actingAs($comment->author)
            ->post(route('comments.reports.store', $comment), ['reason' => 'spam'])
            ->assertForbidden();
    });

    test('moderators can remove a reported comment, closing its reports', function () {
        $comment = Comment::factory()->create();
        [$first, $second] = Report::factory(2)->for($comment->post)->create(['comment_id' => $comment->id]);
        $postReport = Report::factory()->for($comment->post)->create();

        $this->actingAs(User::factory()->admin()->create())
            ->patch(route('admin.reports.update', $first), ['resolution' => 'remove_comment'])
            ->assertRedirect();

        expect($comment->refresh()->hidden_at)->not->toBeNull()
            ->and($first->refresh()->status)->toBe(ReportStatus::Actioned)
            ->and($second->refresh()->status)->toBe(ReportStatus::Actioned)
            ->and($postReport->refresh()->status)->toBe(ReportStatus::Open);
    });

    test('removing a comment is rejected for a report about the story', function () {
        $report = Report::factory()->create();

        $this->actingAs(User::factory()->admin()->create())
            ->patch(route('admin.reports.update', $report), ['resolution' => 'remove_comment'])
            ->assertSessionHasErrors(['resolution' => 'Only reports about a comment can remove a comment.']);

        expect($report->refresh()->status)->toBe(ReportStatus::Open);
    });
});
