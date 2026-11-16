<?php

namespace App\Actions\Posts;

use Illuminate\Support\Str;
use Tiptap\Editor;
use Tiptap\Extensions\StarterKit;
use Tiptap\Marks\Link;

/**
 * Render a Tiptap document to HTML on the server.
 *
 * Only the whitelisted nodes and marks below are rendered, so unknown node types,
 * arbitrary attributes and unsafe link protocols submitted by a client are dropped.
 */
class RenderPostBody
{
    private const int WORDS_PER_MINUTE = 230;

    private const int EXCERPT_LENGTH = 220;

    /**
     * @param  array<string, mixed>|null  $document
     */
    public function handle(?array $document): RenderedPostBody
    {
        if ($document === null || ($document['content'] ?? []) === []) {
            return new RenderedPostBody(html: '', excerpt: null, readingTimeMinutes: 1, wordCount: 0);
        }

        $editor = $this->editor()->setContent($document);

        $text = trim(html_entity_decode($editor->getText(['blockSeparator' => "\n\n"]), ENT_QUOTES | ENT_HTML5, 'UTF-8'));
        $wordCount = Str::wordCount($text);

        return new RenderedPostBody(
            html: $editor->getHTML(),
            excerpt: $text === '' ? null : Str::limit(Str::squish($text), self::EXCERPT_LENGTH),
            readingTimeMinutes: max(1, (int) ceil($wordCount / self::WORDS_PER_MINUTE)),
            wordCount: $wordCount,
        );
    }

    /**
     * Build an editor that only knows about the formatting the post editor offers.
     */
    private function editor(): Editor
    {
        return new Editor([
            'extensions' => [
                new StarterKit([
                    'heading' => ['levels' => [2, 3]],
                ]),
                new class(['HTMLAttributes' => ['target' => '_blank', 'rel' => 'nofollow noopener noreferrer ugc']]) extends Link
                {
                    /**
                     * Only accept the href from client content; target and rel are always forced.
                     *
                     * @return array<string, array<mixed>>
                     */
                    public function addAttributes(): array
                    {
                        return ['href' => []];
                    }
                },
            ],
        ]);
    }
}
