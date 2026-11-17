<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { useTimeAgo } from '@vueuse/core';
import { read } from '@/routes/notifications';
import type { StoryNotification } from '@/types';

const props = defineProps<{
    notification: StoryNotification;
    compact?: boolean;
}>();

const timeAgo = useTimeAgo(() => props.notification.created_at ?? new Date());
</script>

<template>
    <Link
        :href="read(notification.id)"
        as="button"
        class="flex w-full gap-3 text-left transition hover:bg-accent"
        :class="compact ? 'px-3 py-3' : 'rounded-md px-4 py-4'"
        data-test="notification-item"
    >
        <span
            class="mt-1.5 size-2 shrink-0 rounded-full"
            :class="notification.read_at ? 'bg-transparent' : 'bg-emerald-600'"
        />
        <span class="min-w-0 flex-1">
            <span v-if="!notification.read_at" class="sr-only">Unread: </span>
            <span class="block text-sm">
                <span class="font-semibold">{{
                    notification.data.author.name
                }}</span>
                published
                <span class="font-serif font-bold">{{
                    notification.data.title
                }}</span>
            </span>
            <span
                v-if="!compact && notification.data.excerpt"
                class="mt-1 line-clamp-2 block text-sm text-muted-foreground"
            >
                {{ notification.data.excerpt }}
            </span>
            <span class="mt-1 block text-xs text-muted-foreground">
                {{ timeAgo }}
            </span>
        </span>
    </Link>
</template>
