<?php

namespace Database\Factories;

use App\Actions\Posts\RenderPostBody;
use App\Enums\PostStatus;
use App\Models\Post;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/**
 * @extends Factory<Post>
 */
class PostFactory extends Factory
{
    /**
     * Define the model's default state.
     *
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        $title = Str::of(fake()->sentence(5))->rtrim('.')->toString();
        $body = self::document(array_map(fn (): string => fake()->paragraph(), range(1, 4)));
        $rendered = (new RenderPostBody)->handle($body);

        return [
            'user_id' => User::factory(),
            'title' => $title,
            'slug' => Str::slug($title).'-'.Str::lower(Str::random(8)),
            'body' => $body,
            'body_html' => $rendered->html,
            'excerpt' => $rendered->excerpt,
            'reading_time_minutes' => $rendered->readingTimeMinutes,
            'is_mature' => false,
            'status' => PostStatus::Draft,
            'published_at' => null,
        ];
    }

    /**
     * Build a Tiptap document made of the given paragraphs.
     *
     * @param  array<int, string>  $paragraphs
     * @return array<string, mixed>
     */
    public static function document(array $paragraphs): array
    {
        return [
            'type' => 'doc',
            'content' => array_map(fn (string $paragraph): array => [
                'type' => 'paragraph',
                'content' => [['type' => 'text', 'text' => $paragraph]],
            ], $paragraphs),
        ];
    }

    /**
     * Indicate that the post is published.
     */
    public function published(): static
    {
        return $this->state(fn (array $attributes) => [
            'status' => PostStatus::Published,
            'published_at' => fake()->dateTimeBetween('-1 month'),
        ]);
    }

    /**
     * Indicate that the post is labelled as mature.
     */
    public function mature(): static
    {
        return $this->state(fn (array $attributes) => [
            'is_mature' => true,
        ]);
    }

    /**
     * Indicate that the post was hidden by a moderator.
     */
    public function hidden(): static
    {
        return $this->state(fn (array $attributes) => [
            'status' => PostStatus::Hidden,
            'published_at' => now()->subDay(),
            'hidden_at' => now(),
            'hidden_reason' => 'Illegal content',
        ]);
    }

    /**
     * Indicate that the post has no content yet.
     */
    public function blank(): static
    {
        return $this->state(fn (array $attributes) => [
            'title' => '',
            'body' => null,
            'body_html' => null,
            'excerpt' => null,
        ]);
    }
}
