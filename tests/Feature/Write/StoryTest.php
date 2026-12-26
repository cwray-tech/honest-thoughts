<?php

use App\Enums\PostStatus;
use App\Models\Post;
use App\Models\User;
use Database\Factories\PostFactory;
use Inertia\Testing\AssertableInertia as Assert;

test('guests are redirected to login', function () {
    $this->get(route('dashboard'))->assertRedirect(route('login'));
    $this->post(route('write.store'))->assertRedirect(route('login'));
});

test('authors only see their own stories', function () {
    $author = User::factory()->create();
    $mine = Post::factory()->for($author, 'author')->create();
    Post::factory()->create();

    $this->actingAs($author)
        ->get(route('dashboard'))
        ->assertInertia(fn (Assert $page) => $page
            ->component('write/Index')
            ->has('stories', 1)
            ->where('stories.0.id', $mine->id));
});

test('starting a story creates an empty draft and opens the editor', function () {
    $author = User::factory()->create();

    $response = $this->actingAs($author)->post(route('write.store'));

    $post = $author->posts()->sole();
    $response->assertRedirect(route('write.edit', $post));

    expect($post->status)->toBe(PostStatus::Draft)
        ->and($post->title)->toBe('')
        ->and($post->slug)->toStartWith('untitled-');
});

test('autosave stores the title and the rendered body', function () {
    $post = Post::factory()->blank()->create();

    $this->actingAs($post->author)
        ->patchJson(route('write.update', $post), [
            'title' => '  A Confession ',
            'body' => PostFactory::document(['I never liked jazz.']),
        ])
        ->assertOk()
        ->assertJsonPath('excerpt', 'I never liked jazz.');

    expect($post->refresh())
        ->title->toBe('A Confession')
        ->body_html->toBe('<p>I never liked jazz.</p>')
        ->slug->toStartWith('a-confession-');
});

test('autosave keeps the spaces around formatted words', function () {
    $post = Post::factory()->blank()->create();
    $body = [
        'type' => 'doc',
        'content' => [[
            'type' => 'paragraph',
            'content' => [
                ['type' => 'text', 'text' => 'I '],
                ['type' => 'text', 'text' => 'really', 'marks' => [['type' => 'bold']]],
                ['type' => 'text', 'text' => ' '],
                ['type' => 'text', 'text' => 'mean', 'marks' => [['type' => 'italic']]],
                ['type' => 'text', 'text' => ' it'],
            ],
        ]],
    ];

    $this->actingAs($post->author)
        ->patchJson(route('write.update', $post), ['body' => $body])
        ->assertOk();

    expect($post->refresh())
        ->body->toBe($body)
        ->body_html->toBe('<p>I <strong>really</strong> <em>mean</em> it</p>');
});

test('autosave keeps the slug of a story that has been published', function () {
    $post = Post::factory()->published()->create(['slug' => 'original-slug']);

    $this->actingAs($post->author)
        ->patchJson(route('write.update', $post), ['title' => 'A brand new title'])
        ->assertOk();

    expect($post->refresh()->slug)->toBe('original-slug');
});

test('autosave rejects a body that is not a tiptap document', function () {
    $post = Post::factory()->create();

    $this->actingAs($post->author)
        ->patchJson(route('write.update', $post), ['body' => ['type' => 'html', 'content' => []]])
        ->assertJsonValidationErrors('body.type');
});

test('autosave refuses a body nested deeper than MySQL can store', function () {
    $post = Post::factory()->blank()->create();
    $nestedQuotes = function (int $levels): array {
        $content = [];

        for ($level = 0; $level < $levels; $level++) {
            $content = [['type' => 'blockquote', 'content' => $content]];
        }

        return ['type' => 'doc', 'content' => $content];
    };

    $this->actingAs($post->author)
        ->patchJson(route('write.update', $post), ['body' => $nestedQuotes(48)])
        ->assertOk();

    $this->actingAs($post->author)
        ->patchJson(route('write.update', $post), ['body' => $nestedQuotes(49)])
        ->assertJsonValidationErrors(['body' => 'too many quotes or lists inside each other']);

    expect($post->refresh()->body)->toBe($nestedQuotes(48));
});

test('authors cannot open or change another author\'s story', function () {
    $post = Post::factory()->create();
    $intruder = User::factory()->create();

    $this->actingAs($intruder)->get(route('write.edit', $post))->assertForbidden();
    $this->actingAs($intruder)->patchJson(route('write.update', $post), ['title' => 'Hacked'])->assertForbidden();
    $this->actingAs($intruder)->delete(route('write.destroy', $post))->assertForbidden();

    expect($post->refresh()->trashed())->toBeFalse();
});

test('authors can delete their story', function () {
    $post = Post::factory()->published()->create();

    $this->actingAs($post->author)
        ->delete(route('write.destroy', $post))
        ->assertRedirect(route('dashboard'));

    expect($post->refresh()->trashed())->toBeTrue();
});
