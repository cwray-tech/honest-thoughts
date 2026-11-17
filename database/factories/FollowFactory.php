<?php

namespace Database\Factories;

use App\Models\Follow;
use App\Models\User;
use Illuminate\Database\Eloquent\Factories\Factory;

/**
 * @extends Factory<Follow>
 */
class FollowFactory extends Factory
{
    /**
     * Define the model's default state.
     *
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'follower_id' => User::factory(),
            'author_id' => User::factory(),
            'notify' => false,
        ];
    }

    /**
     * Indicate that the follower wants a notification when the author publishes.
     */
    public function notifying(): static
    {
        return $this->state(fn (array $attributes) => [
            'notify' => true,
        ]);
    }
}
