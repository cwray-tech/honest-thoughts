<?php

use App\Models\Post;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;

describe('feed', function () {
    test('shows published stories to guests but not drafts, hidden or mature stories', function () {
        $published = Post::factory()->published()->create();
        Post::factory()->create();
        Post::factory()->hidden()->create();
        Post::factory()->published()->mature()->create();

        $this->get(route('home'))
            ->assertInertia(fn (Assert $page) => $page
                ->component('Feed')
                ->has('posts.data', 1)
                ->where('posts.data.0.id', $published->id));
    });

    test('includes mature stories for readers who confirmed they are adults', function () {
        Post::factory()->published()->create();
        Post::factory()->published()->mature()->create();

        $this->actingAs(User::factory()->matureContentConfirmed()->create())
            ->get(route('home'))
            ->assertInertia(fn (Assert $page) => $page->has('posts.data', 2));
    });

    test('never exposes author email addresses', function () {
        $post = Post::factory()->published()->create();

        $this->get(route('home'))
            ->assertOk()
            ->assertSee($post->author->name)
            ->assertDontSee($post->author->email);
    });
});

describe('story page', function () {
    test('shows a published story to guests without revealing the author\'s email', function () {
        $post = Post::factory()->published()->create();

        $this->get(route('posts.show', [$post->author, $post]))
            ->assertInertia(fn (Assert $page) => $page
                ->component('posts/Show')
                ->where('post.title', $post->title)
                ->where('post.author', [
                    'username' => $post->author->username,
                    'name' => $post->author->name,
                    'bio' => $post->author->bio,
                ])
                ->where('canReport', false))
            ->assertDontSee($post->author->email);
    });

    test('returns 404 for drafts and hidden stories', function (string $state) {
        $post = Post::factory()->{$state}()->create();

        $this->actingAs(User::factory()->create())
            ->get(route('posts.show', [$post->author, $post]))
            ->assertNotFound();
    })->with(['blank', 'hidden']);

    test('lets the author preview their own draft', function () {
        $post = Post::factory()->create();

        $this->actingAs($post->author)
            ->get(route('posts.show', [$post->author, $post]))
            ->assertInertia(fn (Assert $page) => $page
                ->component('posts/Show')
                ->where('isAuthor', true));
    });

    test('returns 404 when the slug belongs to another author', function () {
        $post = Post::factory()->published()->create();
        $otherAuthor = User::factory()->create();

        $this->get(route('posts.show', [$otherAuthor, $post]))->assertNotFound();
    });

    test('shows the mature gate to readers who have not opted in', function (bool $signedIn) {
        $post = Post::factory()->published()->mature()->create();

        if ($signedIn) {
            $this->actingAs(User::factory()->create());
        }

        $this->get(route('posts.show', [$post->author, $post]))
            ->assertInertia(fn (Assert $page) => $page
                ->component('posts/MatureGate')
                ->missing('post'))
            ->assertDontSee($post->title);
    })->with(['guest' => false, 'signed in' => true]);

    test('shows mature stories to readers who opted in', function () {
        $post = Post::factory()->published()->mature()->create();

        $this->actingAs(User::factory()->matureContentConfirmed()->create())
            ->get(route('posts.show', [$post->author, $post]))
            ->assertInertia(fn (Assert $page) => $page
                ->component('posts/Show')
                ->where('canReport', true));
    });
});

describe('author profile', function () {
    test('lists the author\'s visible stories without their email', function () {
        $author = User::factory()->create();
        Post::factory()->published()->for($author, 'author')->create();
        Post::factory()->for($author, 'author')->create();
        Post::factory()->published()->create();

        $this->get(route('authors.show', $author))
            ->assertInertia(fn (Assert $page) => $page
                ->component('authors/Show')
                ->where('author.username', $author->username)
                ->has('posts.data', 1))
            ->assertDontSee($author->email);
    });
});

describe('mature content opt-in', function () {
    test('records the confirmation and returns the reader to the story', function () {
        $user = User::factory()->create();

        $this->actingAs($user)
            ->post(route('mature-content.store'), ['confirm' => 'on', 'return_to' => '/@someone/a-story'])
            ->assertRedirect('/@someone/a-story');

        expect($user->refresh()->canViewMatureContent())->toBeTrue();
    });

    test('requires the reader to tick the confirmation', function () {
        $user = User::factory()->create();

        $this->actingAs($user)
            ->post(route('mature-content.store'))
            ->assertSessionHasErrors('confirm');

        expect($user->refresh()->canViewMatureContent())->toBeFalse();
    });

    test('never redirects to another site', function (string $returnTo) {
        $this->actingAs(User::factory()->create())
            ->post(route('mature-content.store'), ['confirm' => 'on', 'return_to' => $returnTo])
            ->assertRedirect(route('home'));
    })->with(['https://evil.test', '//evil.test', '/\\evil.test']);
});
