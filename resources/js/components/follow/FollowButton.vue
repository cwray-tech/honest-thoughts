<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { Bell, BellRing, Check, Plus } from '@lucide/vue';
import { ref, watch } from 'vue';
import { Button } from '@/components/ui/button';
import { login } from '@/routes';
import { destroy as unfollow, store as follow } from '@/routes/authors/follow';
import { update as updateNotifications } from '@/routes/authors/follow/notifications';
import type { FollowState } from '@/types';

const props = withDefaults(
    defineProps<{
        username: string;
        authorName: string;
        /** Null on the reader's own profile. */
        state: FollowState | null;
        signedIn: boolean;
        /** Page props to refresh once the server has saved the change. */
        reload?: string[];
        compact?: boolean;
    }>(),
    { reload: () => ['follow'], compact: false },
);

/** Local copy so the buttons respond instantly; reverted if the request fails. */
const current = ref<FollowState>(
    props.state ?? { following: false, notify: false },
);

watch(
    () => props.state,
    (state) => {
        if (state) {
            current.value = { ...state };
        }
    },
);

function send(
    next: FollowState,
    visit: (options: Record<string, unknown>) => void,
): void {
    const previous = { ...current.value };
    current.value = next;

    visit({
        preserveScroll: true,
        preserveState: true,
        only: props.reload,
        onError: () => (current.value = previous),
    });
}

function toggleFollow(): void {
    if (current.value.following) {
        send({ following: false, notify: false }, (options) =>
            router.delete(unfollow.url(props.username), options),
        );

        return;
    }

    send({ following: true, notify: false }, (options) =>
        router.post(follow.url(props.username), {}, options),
    );
}

function toggleNotify(): void {
    const notify = !current.value.notify;

    send({ following: true, notify }, (options) =>
        router.put(
            updateNotifications.url(props.username),
            { notify },
            options,
        ),
    );
}
</script>

<template>
    <div v-if="state !== null || !signedIn" class="flex items-center gap-1">
        <Button
            v-if="!signedIn"
            as-child
            :size="compact ? 'sm' : 'default'"
            variant="outline"
            class="rounded-full"
        >
            <Link :href="login()">
                <Plus />
                Follow
            </Link>
        </Button>

        <template v-else>
            <Button
                :size="compact ? 'sm' : 'default'"
                :variant="current.following ? 'outline' : 'default'"
                class="group rounded-full"
                :aria-pressed="current.following"
                :aria-label="
                    current.following
                        ? `Unfollow ${authorName}`
                        : `Follow ${authorName}`
                "
                data-test="follow-button"
                @click="toggleFollow"
            >
                <template v-if="current.following">
                    <Check class="group-hover:hidden" />
                    <span class="group-hover:hidden">Following</span>
                    <span class="hidden group-hover:inline">Unfollow</span>
                </template>
                <template v-else>
                    <Plus />
                    Follow
                </template>
            </Button>

            <Button
                v-if="current.following"
                variant="ghost"
                :size="compact ? 'icon-sm' : 'icon'"
                class="rounded-full"
                :class="
                    current.notify ? 'text-foreground' : 'text-muted-foreground'
                "
                :aria-pressed="current.notify"
                :aria-label="
                    current.notify
                        ? `Stop notifying me when ${authorName} publishes`
                        : `Notify me when ${authorName} publishes`
                "
                :title="
                    current.notify
                        ? 'You’ll be notified about new stories'
                        : 'Get notified about new stories'
                "
                data-test="follow-notify-button"
                @click="toggleNotify"
            >
                <BellRing v-if="current.notify" class="fill-current" />
                <Bell v-else />
            </Button>
        </template>
    </div>
</template>
