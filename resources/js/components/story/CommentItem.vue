<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { useTimeAgo } from '@vueuse/core';
import { ref } from 'vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import ReportDialog from '@/components/ReportDialog.vue';
import CommentComposer from '@/components/story/CommentComposer.vue';
import { Badge } from '@/components/ui/badge';
import { show as authorProfile } from '@/routes/authors';
import { destroy } from '@/routes/comments';
import { store as reportComment } from '@/routes/comments/reports';
import type { Comment, SelectOption } from '@/types';

const props = defineProps<{
    comment: Comment;
    postId: number;
    threadId: number;
    canComment: boolean;
    reportReasons: SelectOption[];
    isReply?: boolean;
}>();

const replying = ref(false);
const timeAgo = useTimeAgo(() => props.comment.created_at);

function deleteComment(): void {
    router.visit(destroy(props.comment.id), {
        preserveScroll: true,
        only: ['comments', 'commentsCount'],
        reset: ['comments'],
    });
}
</script>

<template>
    <div :class="isReply ? 'border-l-2 pl-4' : ''" :data-comment="comment.id">
        <p
            v-if="comment.is_removed"
            class="text-sm text-muted-foreground italic"
        >
            [deleted]
        </p>

        <template v-else>
            <div class="flex flex-wrap items-center gap-2 text-sm">
                <Link
                    v-if="comment.author"
                    :href="authorProfile(comment.author.username)"
                    class="font-medium hover:underline"
                >
                    {{ comment.author.name }}
                </Link>
                <Badge v-if="comment.is_post_author" variant="secondary">
                    Author
                </Badge>
                <span class="text-muted-foreground">{{ timeAgo }}</span>
            </div>

            <p class="mt-1 text-[0.95rem] leading-relaxed whitespace-pre-line">
                {{ comment.body }}
            </p>

            <div class="mt-1 -ml-2 flex items-center gap-1">
                <button
                    v-if="canComment"
                    type="button"
                    class="h-7 rounded px-2 text-xs text-muted-foreground hover:text-foreground"
                    data-test="reply-button"
                    @click="replying = !replying"
                >
                    Reply
                </button>
                <ConfirmDialog
                    v-if="comment.can_delete"
                    title="Delete this comment?"
                    :description="
                        comment.replies?.length
                            ? 'Your comment will be removed. Replies to it stay visible under a [deleted] placeholder.'
                            : 'Your comment will be removed from this story.'
                    "
                    confirm-label="Delete comment"
                    @confirm="deleteComment"
                >
                    <button
                        type="button"
                        class="h-7 rounded px-2 text-xs text-muted-foreground hover:text-destructive"
                        data-test="delete-comment"
                    >
                        Delete
                    </button>
                </ConfirmDialog>
                <ReportDialog
                    v-if="comment.can_report"
                    :action="reportComment.form(comment.id)"
                    :reasons="reportReasons"
                    title="Report this comment"
                    compact
                />
            </div>

            <CommentComposer
                v-if="replying"
                class="mt-3"
                :post-id="postId"
                :reply-to="comment.id"
                :initial-body="
                    isReply && comment.author
                        ? `@${comment.author.username} `
                        : ''
                "
                autofocus
                @posted="replying = false"
                @cancel="replying = false"
            />
        </template>

        <div v-if="comment.replies?.length" class="mt-4 grid gap-4">
            <CommentItem
                v-for="reply in comment.replies"
                :key="reply.id"
                :comment="reply"
                :post-id="postId"
                :thread-id="threadId"
                :can-comment="canComment"
                :report-reasons="reportReasons"
                is-reply
            />
        </div>
    </div>
</template>
