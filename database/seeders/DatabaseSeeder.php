<?php

namespace Database\Seeders;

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
        User::factory()->admin()->create([
            'name' => 'The Moderator',
            'username' => 'moderator',
            'email' => 'admin@example.com',
        ]);

        User::factory()->create([
            'name' => 'Quiet Fox',
            'username' => 'quietfox',
            'email' => 'test@example.com',
        ]);

        $this->call(StarterContentSeeder::class);
    }
}
