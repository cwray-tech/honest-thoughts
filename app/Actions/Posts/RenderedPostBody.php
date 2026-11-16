<?php

namespace App\Actions\Posts;

final readonly class RenderedPostBody
{
    public function __construct(
        public string $html,
        public ?string $excerpt,
        public int $readingTimeMinutes,
        public int $wordCount,
    ) {}
}
