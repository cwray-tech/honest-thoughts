<?php

use App\Actions\Posts\RenderShareImage;
use App\Models\Post;

describe('share image', function () {
    test('is a 1200 by 630 PNG for a published story', function () {
        $post = Post::factory()->published()->create();

        $response = $this->get(route('posts.share-image', [$post->author, $post]))
            ->assertOk()
            ->assertHeader('Content-Type', 'image/png');

        expect(getimagesizefromstring($response->getContent()))
            ->{0}->toBe(1200)
            ->{1}->toBe(630);
    });

    test('is not available for stories guests cannot read', function (Closure $makePost) {
        $post = $makePost();

        $this->get(route('posts.share-image', [$post->author, $post]))->assertNotFound();
    })->with([
        'draft' => [fn () => Post::factory()->create()],
        'hidden' => [fn () => Post::factory()->hidden()->create()],
        'mature' => [fn () => Post::factory()->published()->mature()->create()],
    ]);

    test('leads with the key quote when the author chose one', function () {
        $render = app(RenderShareImage::class);

        expect($render->headline(Post::factory()->make(['title' => 'My title', 'share_quote' => '  "Say   it plainly."  '])))
            ->toBe('“Say it plainly.”')
            ->and($render->headline(Post::factory()->make(['title' => 'My title', 'share_quote' => null])))
            ->toBe('My title');
    });

    test('shows the site address without its scheme', function () {
        config(['app.url' => 'https://www.honestthoughts.example']);

        expect(app(RenderShareImage::class)->siteAddress())->toBe('honestthoughts.example');
    });
});

describe('story page link preview tags', function () {
    test('point to the share image for stories guests can read', function () {
        $post = Post::factory()->published()->create();

        $this->get(route('posts.show', [$post->author, $post]))
            ->assertOk()
            ->assertSee('<meta property="og:image" content="'.e(route('posts.share-image', [$post->author, $post])), false)
            ->assertSee('<meta name="twitter:card" content="summary_large_image">', false);
    });

    test('are left out for mature stories', function () {
        $post = Post::factory()->published()->mature()->create();

        $this->get(route('posts.show', [$post->author, $post]))
            ->assertOk()
            ->assertDontSee('og:image', false);
    });
});

describe('publishing a key quote', function () {
    test('saves the quote for the share image', function () {
        $post = Post::factory()->create();

        $this->actingAs($post->author)
            ->post(route('write.publish', $post), ['is_mature' => false, 'share_quote' => '  Some   honest words.  '])
            ->assertRedirect();

        expect($post->refresh()->share_quote)->toBe('Some honest words.');
    });

    test('clears the quote when left empty', function () {
        $post = Post::factory()->published()->create(['share_quote' => 'Old quote']);

        $this->actingAs($post->author)
            ->post(route('write.publish', $post), ['is_mature' => false, 'share_quote' => ''])
            ->assertRedirect();

        expect($post->refresh()->share_quote)->toBeNull();
    });

    test('rejects quotes longer than 280 characters', function () {
        $post = Post::factory()->create();

        $this->actingAs($post->author)
            ->post(route('write.publish', $post), ['is_mature' => false, 'share_quote' => str_repeat('a', 281)])
            ->assertSessionHasErrors('share_quote');
    });
});
