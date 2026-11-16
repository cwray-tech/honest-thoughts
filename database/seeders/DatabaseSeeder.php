<?php

namespace Database\Seeders;

use App\Models\Post;
use App\Models\User;
use Illuminate\Database\Console\Seeds\WithoutModelEvents;
use Illuminate\Database\Seeder;

class DatabaseSeeder extends Seeder
{
    use WithoutModelEvents;

    /**
     * Seed the application's database.
     */
    public function run(): void
    {
        $admin = User::factory()->admin()->create([
            'name' => 'The Moderator',
            'username' => 'moderator',
            'email' => 'admin@example.com',
        ]);

        $writer = User::factory()->create([
            'name' => 'Quiet Fox',
            'username' => 'quietfox',
            'email' => 'test@example.com',
        ]);

        Post::factory(3)->published()->for($writer, 'author')->create();
        Post::factory()->published()->mature()->for($writer, 'author')->create();
        Post::factory()->for($writer, 'author')->create();

        User::factory(5)
            ->has(Post::factory(2)->published(), 'posts')
            ->create();

        Post::factory()->published()->for($admin, 'author')->create();
    }
}
