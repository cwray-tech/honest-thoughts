<?php

namespace Database\Seeders;

use App\Actions\Comments\AddComment;
use App\Actions\Posts\GeneratePostSlug;
use App\Actions\Posts\RenderPostBody;
use App\Actions\Reactions\ReactToPost;
use App\Enums\PostStatus;
use App\Enums\ReactionType;
use App\Jobs\NotifyFollowersOfNewStory;
use App\Models\Comment;
use App\Models\Follow;
use App\Models\Post;
use App\Models\User;
use Carbon\CarbonImmutable;
use Illuminate\Database\Seeder;
use Illuminate\Support\Arr;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;

/**
 * Seeds a set of hand-written starter stories, pen names, comments and reactions
 * so a fresh install has something worth reading. Safe to run more than once.
 */
class StarterContentSeeder extends Seeder
{
    public function __construct(
        private readonly RenderPostBody $renderPostBody,
        private readonly GeneratePostSlug $generatePostSlug,
        private readonly AddComment $addComment,
        private readonly ReactToPost $reactToPost,
    ) {}

    /**
     * Seed the starter content.
     */
    public function run(): void
    {
        /** @var array<int, array{name: string, username: string, bio: string, stories: array<int, array{title: string, days_ago: int|null, body: array<int, string>, comments?: array<int, array{by: string, body: string, replies?: array<int, array{by: string, body: string}>}>}>}> $authors */
        $authors = require __DIR__.'/data/starter-stories.php';

        $pens = collect($authors)->mapWithKeys(fn (array $author): array => [
            $author['username'] => $this->penName($author['name'], $author['username'], $author['bio']),
        ]);

        $published = collect();

        foreach ($authors as $author) {
            foreach ($author['stories'] as $story) {
                $post = $this->story($pens[$author['username']], $story['title'], $story['body'], $story['days_ago']);

                if ($post === null || ! $post->wasRecentlyCreated || $post->status !== PostStatus::Published) {
                    continue;
                }

                $this->comments($post, $pens, $story['comments'] ?? []);
                $this->reactions($post, $pens);
                $published->push($post);
            }
        }

        $this->follows($pens->values());

        $published->sortByDesc('published_at')->unique('user_id')->each(
            fn (Post $post) => (new NotifyFollowersOfNewStory($post))->handle(),
        );
    }

    /**
     * Have each pen name follow the next three, with notifications on for the first.
     *
     * @param  Collection<int, User>  $pens
     */
    private function follows(Collection $pens): void
    {
        foreach ($pens as $index => $follower) {
            foreach (range(1, 3) as $offset) {
                $author = $pens[($index + $offset) % $pens->count()];

                Follow::firstOrCreate(
                    ['follower_id' => $follower->id, 'author_id' => $author->id],
                    ['notify' => $offset === 1],
                );
            }
        }
    }

    /**
     * Find or create the account behind a pen name. New accounts get a random password.
     */
    private function penName(string $name, string $username, string $bio): User
    {
        $user = User::firstOrCreate(['username' => $username], [
            'name' => $name,
            'bio' => $bio,
            'email' => $username.'@example.com',
            'password' => Str::password(32),
        ]);

        if ($user->email_verified_at === null) {
            $user->forceFill(['email_verified_at' => now()])->save();
        }

        return $user;
    }

    /**
     * Create a story unless the author already has one with this title.
     *
     * @param  array<int, string>  $lines
     */
    private function story(User $author, string $title, array $lines, ?int $daysAgo): ?Post
    {
        if ($author->posts()->withTrashed()->where('title', $title)->exists()) {
            return null;
        }

        $body = $this->document($lines);
        $rendered = $this->renderPostBody->handle($body);
        $publishedAt = $daysAgo === null ? null : CarbonImmutable::now()->subDays($daysAgo)->subMinutes(random_int(0, 600));

        $post = new Post([
            'title' => $title,
            'slug' => $this->generatePostSlug->handle($title),
            'body' => $body,
            'body_html' => $rendered->html,
            'excerpt' => $rendered->excerpt,
            'reading_time_minutes' => $rendered->readingTimeMinutes,
            'is_mature' => false,
            'comments_enabled' => true,
            'status' => $publishedAt === null ? PostStatus::Draft : PostStatus::Published,
            'published_at' => $publishedAt,
        ]);

        $post->author()->associate($author);
        $post->created_at = $publishedAt ?? now();
        $post->updated_at = $publishedAt ?? now();
        $post->save();

        return $post;
    }

    /**
     * Build a Tiptap document. Lines starting with "## " become headings.
     *
     * @param  array<int, string>  $lines
     * @return array<string, mixed>
     */
    private function document(array $lines): array
    {
        return [
            'type' => 'doc',
            'content' => array_map(function (string $line): array {
                if (str_starts_with($line, '## ')) {
                    return [
                        'type' => 'heading',
                        'attrs' => ['level' => 2],
                        'content' => [['type' => 'text', 'text' => substr($line, 3)]],
                    ];
                }

                return [
                    'type' => 'paragraph',
                    'content' => [['type' => 'text', 'text' => $line]],
                ];
            }, $lines),
        ];
    }

    /**
     * Add the story's comment threads, spaced out after it was published.
     *
     * @param  Collection<string, User>  $pens
     * @param  array<int, array{by: string, body: string, replies?: array<int, array{by: string, body: string}>}>  $threads
     */
    private function comments(Post $post, Collection $pens, array $threads): void
    {
        $postedAt = CarbonImmutable::parse($post->published_at);

        foreach ($threads as $thread) {
            $postedAt = $postedAt->addMinutes(random_int(20, 300));
            $root = $this->comment($post, $pens[$thread['by']], $thread['body'], $postedAt);

            foreach ($thread['replies'] ?? [] as $reply) {
                $postedAt = $postedAt->addMinutes(random_int(10, 180));
                $this->comment($post, $pens[$reply['by']], $reply['body'], $postedAt, $root);
            }
        }
    }

    /**
     * Add one comment and backdate it so threads read in a natural order.
     */
    private function comment(Post $post, User $author, string $body, CarbonImmutable $postedAt, ?Comment $replyTo = null): Comment
    {
        $postedAt = $postedAt->isFuture() ? CarbonImmutable::now() : $postedAt;
        $comment = $this->addComment->handle($author, $post, $body, $replyTo);

        $comment->forceFill(['created_at' => $postedAt, 'updated_at' => $postedAt])->saveQuietly();

        return $comment;
    }

    /**
     * Have a few of the other pen names react to the story.
     *
     * @param  Collection<string, User>  $pens
     */
    private function reactions(Post $post, Collection $pens): void
    {
        $readers = $pens->reject(fn (User $user): bool => $user->is($post->author))->values();

        foreach ($readers->random(random_int(2, $readers->count())) as $reader) {
            $this->reactToPost->handle($reader, $post, Arr::random(ReactionType::cases()));
        }
    }
}
