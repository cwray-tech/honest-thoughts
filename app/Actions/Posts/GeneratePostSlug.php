<?php

namespace App\Actions\Posts;

use Illuminate\Support\Str;

class GeneratePostSlug
{
    /**
     * Build a URL slug from the title with a random suffix so titles never collide.
     */
    public function handle(string $title): string
    {
        $base = Str::of($title)->slug()->limit(60, '')->trim('-')->toString();

        return ($base === '' ? 'untitled' : $base).'-'.Str::lower(Str::random(8));
    }
}
