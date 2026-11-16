<?php

namespace App\Models;

use App\Enums\PostStatus;
use Carbon\CarbonImmutable;
use Database\Factories\PostFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Attributes\Scope;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\SoftDeletes;

/**
 * @property int $id
 * @property int $user_id
 * @property string $title
 * @property string $slug
 * @property string|null $excerpt
 * @property array<string, mixed>|null $body
 * @property string|null $body_html
 * @property int $reading_time_minutes
 * @property bool $is_mature
 * @property PostStatus $status
 * @property CarbonImmutable|null $published_at
 * @property CarbonImmutable|null $hidden_at
 * @property string|null $hidden_reason
 * @property CarbonImmutable|null $created_at
 * @property CarbonImmutable|null $updated_at
 * @property CarbonImmutable|null $deleted_at
 * @property-read User $author
 */
#[Fillable(['title', 'slug', 'excerpt', 'body', 'body_html', 'reading_time_minutes', 'is_mature', 'status', 'published_at', 'hidden_at', 'hidden_reason'])]
class Post extends Model
{
    /** @use HasFactory<PostFactory> */
    use HasFactory, SoftDeletes;

    /**
     * The model's default attribute values.
     *
     * @var array<string, mixed>
     */
    protected $attributes = [
        'title' => '',
        'status' => 'draft',
        'is_mature' => false,
        'reading_time_minutes' => 1,
    ];

    /**
     * Get the attributes that should be cast.
     *
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'body' => 'array',
            'is_mature' => 'boolean',
            'status' => PostStatus::class,
            'published_at' => 'datetime',
            'hidden_at' => 'datetime',
        ];
    }

    /**
     * Get the author of the post.
     *
     * @return BelongsTo<User, $this>
     */
    public function author(): BelongsTo
    {
        return $this->belongsTo(User::class, 'user_id');
    }

    /**
     * Get the reports filed against the post.
     *
     * @return HasMany<Report, $this>
     */
    public function reports(): HasMany
    {
        return $this->hasMany(Report::class);
    }

    /**
     * Determine whether the post is publicly published.
     */
    public function isPublished(): bool
    {
        return $this->status === PostStatus::Published;
    }

    /**
     * Scope the query to publicly published posts, newest first.
     *
     * @param  Builder<Post>  $query
     */
    #[Scope]
    protected function published(Builder $query): void
    {
        $query->where('status', PostStatus::Published)
            ->whereNotNull('published_at')
            ->latest('published_at');
    }

    /**
     * Scope the query to published posts the given viewer may see in listings.
     *
     * @param  Builder<Post>  $query
     */
    #[Scope]
    protected function visibleTo(Builder $query, ?User $viewer): void
    {
        $query->published();

        if (! $viewer?->canViewMatureContent()) {
            $query->where('is_mature', false);
        }
    }
}
