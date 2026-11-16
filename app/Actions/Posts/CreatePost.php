<?php

namespace App\Actions\Posts;

use App\Enums\PostStatus;
use App\Models\Post;
use App\Models\User;

class CreatePost
{
    public function __construct(private GeneratePostSlug $generatePostSlug) {}

    /**
     * Start a new, empty draft for the author.
     */
    public function handle(User $author): Post
    {
        return $author->posts()->create([
            'slug' => $this->generatePostSlug->handle(''),
            'status' => PostStatus::Draft,
        ]);
    }
}
