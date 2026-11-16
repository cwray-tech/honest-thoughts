<?php

use App\Actions\Posts\RenderPostBody;
use Database\Factories\PostFactory;

test('renders whitelisted formatting to html', function () {
    $rendered = (new RenderPostBody)->handle([
        'type' => 'doc',
        'content' => [
            ['type' => 'heading', 'attrs' => ['level' => 2], 'content' => [['type' => 'text', 'text' => 'Chapter one']]],
            ['type' => 'paragraph', 'content' => [
                ['type' => 'text', 'text' => 'Bold move', 'marks' => [['type' => 'bold']]],
            ]],
        ],
    ]);

    expect($rendered->html)->toBe('<h2>Chapter one</h2><p><strong>Bold move</strong></p>');
});

test('escapes html typed into the story text', function () {
    $rendered = (new RenderPostBody)->handle(PostFactory::document(['<script>alert("x")</script>']));

    expect($rendered->html)
        ->toContain('&lt;script&gt;')
        ->not->toContain('<script>');
});

test('drops node types and attributes the editor does not offer', function () {
    $rendered = (new RenderPostBody)->handle([
        'type' => 'doc',
        'content' => [
            ['type' => 'iframe', 'attrs' => ['src' => 'https://evil.test']],
            ['type' => 'paragraph', 'attrs' => ['onclick' => 'steal()'], 'content' => [['type' => 'text', 'text' => 'Hello']]],
        ],
    ]);

    expect($rendered->html)
        ->not->toContain('iframe')
        ->not->toContain('onclick')
        ->toContain('Hello');
});

test('strips javascript links and forces safe link attributes', function () {
    $link = fn (string $href, array $extraAttributes = []): array => [
        'type' => 'paragraph',
        'content' => [[
            'type' => 'text',
            'text' => 'click',
            'marks' => [['type' => 'link', 'attrs' => ['href' => $href, ...$extraAttributes]]],
        ]],
    ];

    $rendered = (new RenderPostBody)->handle([
        'type' => 'doc',
        'content' => [
            $link('javascript:alert(1)'),
            $link('https://example.com', ['rel' => 'opener', 'class' => 'phish']),
        ],
    ]);

    expect($rendered->html)
        ->not->toContain('javascript:')
        ->not->toContain('phish')
        ->toContain('href="https://example.com"')
        ->toContain('rel="nofollow noopener noreferrer ugc"');
});

test('derives the excerpt and reading time from the text', function () {
    $rendered = (new RenderPostBody)->handle(PostFactory::document([
        str_repeat('word ', 460),
        'Tom &amp; Jerry',
    ]));

    expect($rendered->readingTimeMinutes)->toBe(3)
        ->and($rendered->excerpt)->toStartWith('word word')
        ->and(mb_strlen($rendered->excerpt))->toBeLessThanOrEqual(223);
});

test('returns an empty result for an empty document', function () {
    $rendered = (new RenderPostBody)->handle(['type' => 'doc', 'content' => []]);

    expect($rendered->html)->toBe('')
        ->and($rendered->excerpt)->toBeNull()
        ->and($rendered->readingTimeMinutes)->toBe(1);
});
