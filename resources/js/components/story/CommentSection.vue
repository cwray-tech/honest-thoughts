<script setup lang="ts">
import { InfiniteScroll, Link } from '@inertiajs/vue3';
import CommentComposer from '@/components/story/CommentComposer.vue';
import CommentItem from '@/components/story/CommentItem.vue';
import { login } from '@/routes';
import type { Comment, Paginated, SelectOption } from '@/types';

defineProps<{
    postId: number;
    comments: Paginated<Comment>;
    commentsCount: number;
    commentsEnabled: boolean;
    canComment: boolean;
    signedIn: boolean;
    reportReasons: SelectOption[];
}>();
</script>

<template>
    <section class="mt-16 border-t pt-10" aria-labelledby="responses-heading">
        <h2 id="responses-heading" class="text-xl font-bold">
            Responses ({{ commentsCount }})
        </h2>

        <div class="mt-6">
            <p
                v-if="!commentsEnabled"
                class="rounded-md bg-muted/50 p-4 text-sm text-muted-foreground"
            >
                The author turned off responses for this story.
            </p>
            <p
                v-else-if="!signedIn"
                class="rounded-md bg-muted/50 p-4 text-sm text-muted-foreground"
            >
                <Link
                    :href="login()"
                    class="font-medium text-foreground underline"
                >
                    Sign in
                </Link>
                to respond. You'll appear under your pen name.
            </p>
            <CommentComposer v-else-if="canComment" :post-id="postId" />
        </div>

        <InfiniteScroll data="comments" class="mt-8 grid gap-8">
            <CommentItem
                v-for="comment in comments.data"
                :key="comment.id"
                :comment="comment"
                :post-id="postId"
                :thread-id="comment.id"
                :can-comment="canComment"
                :report-reasons="reportReasons"
            />

            <template #loading>
                <div class="grid gap-2">
                    <div class="h-4 w-32 animate-pulse rounded bg-muted" />
                    <div class="h-4 w-full animate-pulse rounded bg-muted" />
                </div>
            </template>
        </InfiniteScroll>
    </section>
</template>
