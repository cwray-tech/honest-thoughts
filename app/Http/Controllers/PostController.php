<?php

namespace App\Http\Controllers;

use App\Actions\Posts\RenderShareImage;
use App\Enums\ReactionType;
use App\Enums\ReportReason;
use App\Http\Resources\AuthorResource;
use App\Http\Resources\CommentResource;
use App\Http\Resources\PostResource;
use App\Models\Comment;
use App\Models\Post;
use App\Models\User;
use Illuminate\Contracts\Pagination\LengthAwarePaginator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class PostController extends Controller
{
    /**
     * Show a story, or the mature content gate when the reader has not opted in.
     */
    public function show(Request $request, User $user, Post $post): Response
    {
        if (! Gate::allows('view', $post)) {
            abort(404);
        }

        $viewer = $request->user();
        $post->setRelation('author', $user);

        if (! $post->isReadableBy($viewer)) {
            return Inertia::render('posts/MatureGate', [
                'author' => AuthorResource::make($user),
            ]);
        }

        return Inertia::render('posts/Show', [
            'post' => PostResource::make($post),
            'isAuthor' => $viewer?->id === $post->user_id,
            'follow' => fn (): ?array => $viewer?->followStateFor($user),
            'canReport' => $viewer !== null && Gate::allows('report', $post),
            'canReact' => $viewer !== null && Gate::allows('react', $post),
            'canComment' => $viewer !== null && Gate::allows('comment', $post),
            'commentsEnabled' => $post->comments_enabled,
            'commentsCount' => fn (): int => $post->comments()->whereNull('hidden_at')->count(),
            'reactions' => fn (): array => $this->reactionSummary($post, $viewer),
            'comments' => Inertia::scroll(fn () => CommentResource::collection($this->comments($post))),
            'reactionTypes' => collect(ReactionType::cases())->map(fn (ReactionType $type): array => [
                'value' => $type->value,
                'label' => $type->label(),
                'emoji' => $type->emoji(),
            ]),
            'reportReasons' => collect(ReportReason::cases())->map(fn (ReportReason $reason): array => [
                'value' => $reason->value,
                'label' => $reason->label(),
            ]),
        ])->withViewData('openGraph', $this->openGraph($user, $post));
    }

    /**
     * The Open Graph tags for link previews, only for stories anyone may read.
     *
     * @return array{type: string, title: string, description: string|null, url: string, image: string}|null
     */
    private function openGraph(User $user, Post $post): ?array
    {
        if (! $post->isReadableBy(null)) {
            return null;
        }

        return [
            'type' => 'article',
            'title' => $post->title,
            'description' => $post->excerpt,
            'url' => route('posts.show', [$user, $post]),
            'image' => route('posts.share-image', [
                $user,
                $post,
                'v' => substr(md5(RenderShareImage::VERSION.'|'.$post->title.'|'.$post->share_quote), 0, 8),
            ]),
        ];
    }

    /**
     * Count the post's reactions by type and find the viewer's own reaction.
     *
     * @return array{counts: array<string, int>, mine: string|null}
     */
    private function reactionSummary(Post $post, ?User $viewer): array
    {
        $counts = $post->reactions()
            ->selectRaw('type, count(*) as aggregate')
            ->groupBy('type')
            ->pluck('aggregate', 'type')
            ->map(fn (mixed $count): int => (int) $count)
            ->all();

        $mine = $viewer === null
            ? null
            : $post->reactions()->where('user_id', $viewer->id)->value('type');

        return [
            'counts' => $counts,
            'mine' => $mine instanceof ReactionType ? $mine->value : $mine,
        ];
    }

    /**
     * Get a page of top-level comment threads, oldest first.
     *
     * Deleted or removed threads are kept only while they still have visible replies.
     *
     * @return LengthAwarePaginator<int, Comment>
     */
    private function comments(Post $post): LengthAwarePaginator
    {
        $threads = $post->comments()
            ->withTrashed()
            ->whereNull('parent_id')
            ->where(fn (Builder $query) => $query
                ->where(fn (Builder $query) => $query->whereNull('deleted_at')->whereNull('hidden_at'))
                ->orWhereHas('replies', fn (Builder $replies) => $replies->whereNull('hidden_at')))
            ->with([
                'author',
                'replies' => fn (HasMany $replies) => $replies->whereNull('hidden_at')->with('author'),
            ])
            ->oldest()
            ->paginate(20);

        $threads->each(function (Comment $comment) use ($post): void {
            $comment->setRelation('post', $post);
            $comment->replies->each(fn (Comment $reply) => $reply->setRelation('post', $post));
        });

        return $threads;
    }
}
