<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { Bell } from '@lucide/vue';
import { computed, onUnmounted, ref } from 'vue';
import NotificationItem from '@/components/NotificationItem.vue';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Spinner } from '@/components/ui/spinner';
import { index as notificationsIndex, readAll } from '@/routes/notifications';

const page = usePage();
const unreadCount = computed(() => page.props.notifications.unread_count);
const recent = computed(() => page.props.notifications.recent);
const loading = ref(false);
const open = ref(false);

/** The layout persists between pages, so close the menu when the reader goes to another page. */
onUnmounted(
    router.on('start', (event) => {
        if (event.detail.visit.only.length === 0) {
            open.value = false;
        }
    }),
);

const badge = computed(() =>
    unreadCount.value > 9 ? '9+' : String(unreadCount.value),
);

/** Recent notifications are an optional prop, only fetched when the menu opens. */
function onOpenChange(open: boolean): void {
    if (!open) {
        return;
    }

    loading.value = recent.value === undefined;

    router.reload({
        only: ['notifications'],
        onFinish: () => (loading.value = false),
    });
}

function markAllRead(): void {
    router.post(
        readAll.url(),
        {},
        { preserveScroll: true, only: ['notifications'] },
    );
}
</script>

<template>
    <DropdownMenu v-model:open="open" @update:open="onOpenChange">
        <DropdownMenuTrigger as-child>
            <Button
                variant="ghost"
                size="icon"
                class="relative rounded-full"
                :aria-label="
                    unreadCount > 0
                        ? `Notifications, ${unreadCount} unread`
                        : 'Notifications'
                "
                data-test="notification-bell"
            >
                <Bell class="size-5" />
                <span
                    v-if="unreadCount > 0"
                    class="absolute top-1 right-1 flex h-4 min-w-4 items-center justify-center rounded-full bg-emerald-700 px-1 text-[10px] leading-none font-semibold text-white"
                    aria-hidden="true"
                    data-test="notification-badge"
                >
                    {{ badge }}
                </span>
            </Button>
        </DropdownMenuTrigger>

        <DropdownMenuContent
            align="end"
            class="w-80 max-w-[calc(100vw-2rem)] p-0"
        >
            <div class="flex items-center justify-between px-3 py-2">
                <DropdownMenuLabel class="p-0">Notifications</DropdownMenuLabel>
                <button
                    v-if="unreadCount > 0"
                    type="button"
                    class="text-xs text-muted-foreground hover:text-foreground"
                    @click="markAllRead"
                >
                    Mark all read
                </button>
            </div>
            <DropdownMenuSeparator class="m-0" />

            <div
                v-if="loading || recent === undefined"
                class="flex justify-center py-6"
            >
                <Spinner />
            </div>
            <ul
                v-else-if="recent && recent.length > 0"
                class="max-h-96 divide-y overflow-y-auto"
            >
                <li v-for="notification in recent" :key="notification.id">
                    <NotificationItem :notification="notification" compact />
                </li>
            </ul>
            <p
                v-else
                class="px-3 py-6 text-center text-sm text-muted-foreground"
            >
                Nothing yet. Turn on the bell next to an author you follow to
                hear when they publish.
            </p>

            <DropdownMenuSeparator class="m-0" />
            <Link
                :href="notificationsIndex()"
                class="block px-3 py-2 text-center text-sm font-medium hover:bg-accent"
            >
                See all notifications
            </Link>
        </DropdownMenuContent>
    </DropdownMenu>
</template>
