<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ArrowLeft, ArrowRight } from '@lucide/vue';
import { computed, nextTick } from 'vue';
import { Button } from '@/components/ui/button';
import { RESPOND_ID } from '@/composables/useReadingPlace';
import { show as showPage } from '@/routes/posts/pages';
import type { Post } from '@/types';

const props = defineProps<{
    post: Post;
    commentsCount: number;
    commentsEnabled: boolean;
}>();

const isLastPage = computed(() => props.post.page === props.post.pages_count);

function pageUrl(page: number): string {
    return showPage.url({
        user: props.post.author.username,
        post: props.post.slug,
        page,
    });
}

/** Keyboard and screen reader users carry on from where the new page opens. */
async function focusOn(id: string): Promise<void> {
    await nextTick();
    document.getElementById(id)?.focus({ preventScroll: true });
}
</script>

<template>
    <nav class="mt-12" aria-label="Story pages">
        <div
            class="grid grid-cols-[1fr_auto_1fr] items-center gap-2 border-t pt-6"
        >
            <Button
                v-if="post.page > 1"
                as-child
                variant="outline"
                class="h-11 justify-self-start rounded-full px-4"
            >
                <Link
                    :href="pageUrl(post.page - 1)"
                    rel="prev"
                    aria-label="Previous page"
                    data-test="previous-page"
                    @success="focusOn('story-page-heading')"
                >
                    <ArrowLeft class="size-4" aria-hidden="true" />
                    Previous
                </Link>
            </Button>
            <span
                class="col-start-2 text-center text-sm text-muted-foreground"
                data-test="page-indicator"
            >
                Page {{ post.page }} of {{ post.pages_count }}
            </span>
            <Button
                v-if="!isLastPage"
                as-child
                class="col-start-3 h-11 justify-self-end rounded-full px-4"
            >
                <Link
                    :href="pageUrl(post.page + 1)"
                    rel="next"
                    aria-label="Next page"
                    data-test="next-page"
                    @success="focusOn('story-page-heading')"
                >
                    Next
                    <ArrowRight class="size-4" aria-hidden="true" />
                </Link>
            </Button>
        </div>

        <p
            v-if="!isLastPage && post.status === 'published'"
            class="mt-6 text-center text-sm text-muted-foreground"
        >
            <Link
                :href="`${pageUrl(post.pages_count)}#${RESPOND_ID}`"
                class="inline-block underline underline-offset-4 hover:text-foreground"
                data-test="skip-to-respond"
                @success="focusOn(RESPOND_ID)"
            >
                Skip to the last page
            </Link>
            to react
            <template v-if="commentsEnabled">
                or read responses ({{ commentsCount }})
            </template>
        </p>
    </nav>
</template>
