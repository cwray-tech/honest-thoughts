<?php

namespace App\Policies;

use App\Enums\PostStatus;
use App\Models\Post;
use App\Models\User;

class PostPolicy
{
    /**
     * Determine whether the user can read the post. Mature gating happens separately.
     */
    public function view(?User $user, Post $post): bool
    {
        return $post->isPublished() || $this->owns($user, $post);
    }

    /**
     * Determine whether the user can edit the post.
     */
    public function update(User $user, Post $post): bool
    {
        return $this->owns($user, $post);
    }

    /**
     * Determine whether the user can delete the post.
     */
    public function delete(User $user, Post $post): bool
    {
        return $this->owns($user, $post);
    }

    /**
     * Determine whether the user can publish the post. Hidden posts stay hidden until a moderator acts.
     */
    public function publish(User $user, Post $post): bool
    {
        return $this->owns($user, $post) && $post->status !== PostStatus::Hidden;
    }

    /**
     * Determine whether the user can move a published post back to drafts.
     */
    public function unpublish(User $user, Post $post): bool
    {
        return $this->owns($user, $post) && $post->isPublished();
    }

    /**
     * Determine whether the user can report the post.
     */
    public function report(User $user, Post $post): bool
    {
        return $post->isPublished() && ! $this->owns($user, $post);
    }

    /**
     * Determine whether the user can react to the post.
     */
    public function react(User $user, Post $post): bool
    {
        return $this->interact($user, $post);
    }

    /**
     * Determine whether the user can comment on the post.
     */
    public function comment(User $user, Post $post): bool
    {
        return $this->interact($user, $post) && $post->comments_enabled;
    }

    /**
     * Determine whether the user can interact with a published post they are allowed to read.
     */
    private function interact(User $user, Post $post): bool
    {
        return $post->isPublished() && $post->isReadableBy($user);
    }

    /**
     * Determine whether the given user wrote the post.
     */
    private function owns(?User $user, Post $post): bool
    {
        return $user !== null && $user->id === $post->user_id;
    }
}
