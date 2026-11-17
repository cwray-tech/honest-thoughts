<?php

namespace App\Models;

use Database\Factories\UserFactory;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\Pivot;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Carbon;
use Laravel\Fortify\Contracts\PasskeyUser;
use Laravel\Fortify\PasskeyAuthenticatable;
use Laravel\Fortify\TwoFactorAuthenticatable;

/**
 * The public identity of a user is their pen name (`name`) and `username`.
 * The email address is private and must never be exposed to other users.
 *
 * @property int $id
 * @property string $name
 * @property string $username
 * @property string|null $bio
 * @property string $email
 * @property Carbon|null $email_verified_at
 * @property string $password
 * @property bool $is_admin
 * @property Carbon|null $mature_content_confirmed_at
 * @property string|null $two_factor_secret
 * @property string|null $two_factor_recovery_codes
 * @property Carbon|null $two_factor_confirmed_at
 * @property string|null $remember_token
 * @property Carbon|null $created_at
 * @property Carbon|null $updated_at
 */
#[Fillable(['name', 'username', 'bio', 'email', 'password'])]
#[Hidden(['password', 'two_factor_secret', 'two_factor_recovery_codes', 'remember_token'])]
class User extends Authenticatable implements MustVerifyEmail, PasskeyUser
{
    /** @use HasFactory<UserFactory> */
    use HasFactory, Notifiable, PasskeyAuthenticatable, TwoFactorAuthenticatable;

    /**
     * The model's default attribute values.
     *
     * @var array<string, mixed>
     */
    protected $attributes = [
        'is_admin' => false,
    ];

    /**
     * Get the attributes that should be cast.
     *
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'email_verified_at' => 'datetime',
            'password' => 'hashed',
            'is_admin' => 'boolean',
            'mature_content_confirmed_at' => 'datetime',
            'two_factor_confirmed_at' => 'datetime',
        ];
    }

    /**
     * Get the posts written by the user.
     *
     * @return HasMany<Post, $this>
     */
    public function posts(): HasMany
    {
        return $this->hasMany(Post::class);
    }

    /**
     * Get the authors this user follows.
     *
     * @return BelongsToMany<User, $this, Pivot, 'follow'>
     */
    public function following(): BelongsToMany
    {
        return $this->belongsToMany(User::class, 'follows', 'follower_id', 'author_id')
            ->as('follow')
            ->withPivot('notify')
            ->withTimestamps();
    }

    /**
     * Get the readers who follow this user.
     *
     * @return BelongsToMany<User, $this, Pivot, 'follow'>
     */
    public function followers(): BelongsToMany
    {
        return $this->belongsToMany(User::class, 'follows', 'author_id', 'follower_id')
            ->as('follow')
            ->withPivot('notify')
            ->withTimestamps();
    }

    /**
     * Describe whether this user follows the given author, for the follow button.
     * Returns null when there is nothing to show, such as on the user's own profile.
     *
     * @return array{following: bool, notify: bool}|null
     */
    public function followStateFor(User $author): ?array
    {
        if ($this->is($author)) {
            return null;
        }

        $follow = Follow::where('follower_id', $this->id)->where('author_id', $author->id)->first();

        return [
            'following' => $follow !== null,
            'notify' => $follow->notify ?? false,
        ];
    }

    /**
     * Determine whether the user has confirmed they are an adult and opted in to mature content.
     */
    public function canViewMatureContent(): bool
    {
        return $this->mature_content_confirmed_at !== null;
    }
}
