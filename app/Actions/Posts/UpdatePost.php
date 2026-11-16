<?php

namespace App\Actions\Posts;

use App\Models\Post;

class UpdatePost
{
    public function __construct(
        private RenderPostBody $renderPostBody,
        private GeneratePostSlug $generatePostSlug,
    ) {}

    /**
     * Save the author's latest changes to a post.
     *
     * @param  array{title?: string|null, body?: array<string, mixed>|null, is_mature?: bool}  $attributes
     */
    public function handle(Post $post, array $attributes): Post
    {
        if (array_key_exists('title', $attributes)) {
            $post->title = trim((string) $attributes['title']);
        }

        if (array_key_exists('body', $attributes)) {
            $rendered = $this->renderPostBody->handle($attributes['body']);

            $post->body = $attributes['body'];
            $post->body_html = $rendered->html;
            $post->excerpt = $rendered->excerpt;
            $post->reading_time_minutes = $rendered->readingTimeMinutes;
        }

        if (array_key_exists('is_mature', $attributes)) {
            $post->is_mature = $attributes['is_mature'];
        }

        if ($post->published_at === null && $post->isDirty('title')) {
            $post->slug = $this->generatePostSlug->handle($post->title);
        }

        $post->save();

        return $post;
    }
}
