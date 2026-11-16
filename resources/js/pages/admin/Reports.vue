<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import Heading from '@/components/Heading.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { index, update } from '@/routes/admin/reports';
import { show as showPost } from '@/routes/posts';
import type { PostStatus } from '@/types';

type QueuedReport = {
    id: number;
    reason: string;
    details: string | null;
    created_at: string;
    comment: {
        id: number;
        body: string;
        is_removed: boolean;
        author: { username: string; name: string };
    } | null;
    post: {
        id: number;
        title: string;
        slug: string;
        excerpt: string | null;
        is_mature: boolean;
        status: PostStatus;
        is_deleted: boolean;
        author: { username: string; name: string };
    };
};

defineOptions({
    layout: {
        breadcrumbs: [{ title: 'Moderation', href: index() }],
    },
});

defineProps<{
    reports: {
        data: QueuedReport[];
        prev_page_url: string | null;
        next_page_url: string | null;
    };
}>();

type Resolution = 'dismiss' | 'hide_post' | 'mark_mature' | 'remove_comment';

function resolve(report: QueuedReport, resolution: Resolution): void {
    router.visit(update(report.id), {
        data: { resolution },
        preserveScroll: true,
    });
}
</script>

<template>
    <Head title="Moderation" />

    <div class="mx-auto w-full max-w-4xl px-4 py-8">
        <Heading
            title="Open reports"
            description="Hide stories that break the law or the rules. Mark unlabelled adult stories as mature. Dismiss everything else."
        />

        <p
            v-if="reports.data.length === 0"
            class="py-16 text-center text-muted-foreground"
        >
            The queue is empty.
        </p>

        <ul class="divide-y">
            <li v-for="report in reports.data" :key="report.id" class="py-6">
                <div class="flex flex-wrap items-center gap-2 text-sm">
                    <Badge variant="secondary">{{ report.reason }}</Badge>
                    <Badge v-if="report.comment" variant="outline">
                        Comment
                    </Badge>
                    <Badge v-if="report.post.is_mature" variant="outline">
                        Mature
                    </Badge>
                    <Badge
                        v-if="report.post.status !== 'published'"
                        variant="outline"
                        class="capitalize"
                    >
                        {{
                            report.post.is_deleted
                                ? 'deleted'
                                : report.post.status
                        }}
                    </Badge>
                    <span class="text-muted-foreground">
                        {{ new Date(report.created_at).toLocaleString() }}
                    </span>
                </div>

                <Link
                    v-if="
                        report.post.status === 'published' &&
                        !report.post.is_deleted
                    "
                    :href="
                        showPost({
                            user: report.post.author.username,
                            post: report.post.slug,
                        })
                    "
                    class="mt-3 block font-serif text-xl font-bold hover:underline"
                >
                    {{ report.post.title }}
                </Link>
                <p v-else class="mt-3 font-serif text-xl font-bold">
                    {{ report.post.title }}
                </p>
                <p class="text-sm text-muted-foreground">
                    by {{ report.post.author.name }} (@{{
                        report.post.author.username
                    }})
                </p>
                <div
                    v-if="report.comment"
                    class="mt-3 rounded-md border bg-muted/40 p-3 text-sm"
                    data-test="reported-comment"
                >
                    <p class="font-medium">
                        {{ report.comment.author.name }} (@{{
                            report.comment.author.username
                        }})
                        <span
                            v-if="report.comment.is_removed"
                            class="font-normal text-muted-foreground"
                        >
                            · already removed
                        </span>
                    </p>
                    <p class="mt-1 whitespace-pre-line">
                        {{ report.comment.body }}
                    </p>
                </div>
                <p
                    v-else-if="report.post.excerpt"
                    class="mt-2 line-clamp-2 text-sm text-muted-foreground"
                >
                    {{ report.post.excerpt }}
                </p>
                <blockquote
                    v-if="report.details"
                    class="mt-3 border-l-2 pl-3 text-sm"
                >
                    {{ report.details }}
                </blockquote>

                <div class="mt-4 flex flex-wrap gap-2">
                    <Button
                        v-if="report.comment"
                        size="sm"
                        variant="destructive"
                        @click="resolve(report, 'remove_comment')"
                    >
                        Remove comment
                    </Button>
                    <Button
                        v-else
                        size="sm"
                        variant="destructive"
                        @click="resolve(report, 'hide_post')"
                    >
                        Hide story
                    </Button>
                    <Button
                        v-if="!report.comment && !report.post.is_mature"
                        size="sm"
                        variant="outline"
                        @click="resolve(report, 'mark_mature')"
                    >
                        Mark mature
                    </Button>
                    <Button
                        size="sm"
                        variant="ghost"
                        @click="resolve(report, 'dismiss')"
                    >
                        Dismiss
                    </Button>
                </div>
            </li>
        </ul>

        <div
            v-if="reports.prev_page_url || reports.next_page_url"
            class="mt-6 flex justify-between"
        >
            <Button
                v-if="reports.prev_page_url"
                as-child
                variant="outline"
                size="sm"
            >
                <Link :href="reports.prev_page_url">Previous</Link>
            </Button>
            <Button
                v-if="reports.next_page_url"
                as-child
                variant="outline"
                size="sm"
                class="ml-auto"
            >
                <Link :href="reports.next_page_url">Next</Link>
            </Button>
        </div>
    </div>
</template>
