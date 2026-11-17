<script setup lang="ts">
import { Head, InfiniteScroll, Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import NotificationItem from '@/components/NotificationItem.vue';
import { Button } from '@/components/ui/button';
import { following } from '@/routes';
import { readAll } from '@/routes/notifications';
import type { Paginated, StoryNotification } from '@/types';

defineProps<{
    /** Named so it does not clash with the shared notifications summary prop. */
    inbox: Paginated<StoryNotification>;
}>();

const page = usePage();
const unreadCount = computed(() => page.props.notifications.unread_count);
</script>

<template>
    <Head title="Notifications" />

    <div class="mx-auto max-w-3xl px-4 py-12">
        <div
            class="flex flex-wrap items-end justify-between gap-4 border-b pb-6"
        >
            <div>
                <h1 class="font-serif text-4xl font-bold tracking-tight">
                    Notifications
                </h1>
                <p class="mt-2 text-muted-foreground">
                    New stories from authors whose bell you’ve turned on.
                </p>
            </div>
            <Button
                v-if="unreadCount > 0"
                as-child
                variant="outline"
                size="sm"
                class="rounded-full"
            >
                <Link
                    :href="readAll()"
                    as="button"
                    preserve-scroll
                    data-test="mark-all-read"
                >
                    Mark all read
                </Link>
            </Button>
        </div>

        <InfiniteScroll data="inbox" class="mt-4 space-y-1">
            <NotificationItem
                v-for="notification in inbox.data"
                :key="notification.id"
                :notification="notification"
            />

            <template #loading>
                <div class="space-y-3 px-4 py-6">
                    <div class="h-4 w-2/3 animate-pulse rounded bg-muted" />
                    <div class="h-3 w-1/3 animate-pulse rounded bg-muted" />
                </div>
            </template>
        </InfiniteScroll>

        <p
            v-if="inbox.data.length === 0"
            class="py-16 text-center text-muted-foreground"
        >
            No notifications yet. Turn on the bell next to an author on
            <Link
                :href="following({ query: { tab: 'authors' } })"
                class="underline underline-offset-4"
            >
                your Following page
            </Link>
            to hear when they publish.
        </p>
    </div>
</template>
