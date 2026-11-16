<?php

namespace App\Http\Resources;

use App\Models\Comment;
use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

/**
 * A comment as readers see it. Removed comments keep their place in the thread
 * but expose neither their text nor their author.
 *
 * @mixin Comment
 */
class CommentResource extends JsonResource
{
    /**
     * Transform the resource into an array.
     *
     * @return array<string, mixed>
     */
    public function toArray(Request $request): array
    {
        $viewer = $request->user();
        $isRemoved = $this->isRemoved();

        return [
            'id' => $this->id,
            'body' => $isRemoved ? null : $this->body,
            'is_removed' => $isRemoved,
            'author' => $isRemoved ? null : AuthorResource::make($this->author),
            'is_post_author' => ! $isRemoved && $this->user_id === $this->post->user_id,
            'created_at' => $this->created_at?->toIso8601String(),
            'can_delete' => ! $isRemoved && $viewer?->can('delete', $this->resource) === true,
            'can_report' => ! $isRemoved && $viewer?->can('report', $this->resource) === true,
            'replies' => CommentResource::collection($this->whenLoaded('replies')),
        ];
    }
}
