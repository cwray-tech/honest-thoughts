<?php

use App\Models\User;
use Laravel\Fortify\Features;

beforeEach(function () {
    $this->skipUnlessFortifyHas(Features::registration());
});

test('registration screen can be rendered', function () {
    $response = $this->get(route('register'));

    $response->assertOk();
});

test('new users can register with a pen name and username', function () {
    $response = $this->post(route('register.store'), [
        'name' => 'Quiet Fox',
        'username' => 'QuietFox',
        'email' => 'test@example.com',
        'password' => 'password',
        'password_confirmation' => 'password',
    ]);

    $this->assertAuthenticated();
    $response->assertRedirect(route('dashboard', absolute: false));

    expect(User::sole())
        ->name->toBe('Quiet Fox')
        ->username->toBe('quietfox');
});

test('registration rejects a username that is already taken', function () {
    User::factory()->create(['username' => 'quietfox']);

    $this->post(route('register.store'), [
        'name' => 'Quiet Fox',
        'username' => 'quietfox',
        'email' => 'test@example.com',
        'password' => 'password',
        'password_confirmation' => 'password',
    ])->assertSessionHasErrors(['username' => 'The username has already been taken.']);

    $this->assertGuest();
});

test('registration rejects usernames with characters that do not fit in a profile url', function (string $username) {
    $this->post(route('register.store'), [
        'name' => 'Quiet Fox',
        'username' => $username,
        'email' => 'test@example.com',
        'password' => 'password',
        'password_confirmation' => 'password',
    ])->assertSessionHasErrors(['username' => 'Usernames may only contain lowercase letters, numbers and underscores.']);

    $this->assertGuest();
})->with(['quiet fox', 'quiet/fox', 'quiet.fox', 'quiet-fox']);
