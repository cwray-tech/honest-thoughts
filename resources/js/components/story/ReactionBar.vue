<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { onClickOutside, useTimeoutFn } from '@vueuse/core';
import { SmilePlus } from '@lucide/vue';
import { computed, ref, useTemplateRef } from 'vue';
import { login } from '@/routes';
import { update as react } from '@/routes/posts/reaction';
import type { ReactionOption, ReactionSummary, ReactionType } from '@/types';

const props = defineProps<{
    postId: number;
    reactions: ReactionSummary;
    options: ReactionOption[];
    canReact: boolean;
    signedIn: boolean;
}>();

/** Only reactions someone has chosen get a pill; the rest live in the picker. */
const usedOptions = computed(() =>
    props.options.filter(
        (option) =>
            (props.reactions.counts[option.value] ?? 0) > 0 ||
            props.reactions.mine === option.value,
    ),
);

const pickerOpen = ref(false);
const picker = useTemplateRef<HTMLElement>('picker');

/** A short delay lets the pointer travel from the plus button into the picker. */
const { start: scheduleClose, stop: cancelClose } = useTimeoutFn(
    () => (pickerOpen.value = false),
    200,
    { immediate: false },
);

function openPicker(): void {
    cancelClose();
    pickerOpen.value = true;
}

function closePicker(): void {
    cancelClose();
    pickerOpen.value = false;
}

onClickOutside(picker, closePicker);

/**
 * Apply the reader's choice immediately; Inertia rolls it back if the request fails.
 */
function choose(type: ReactionType): void {
    closePicker();

    router
        .optimistic<{ reactions: ReactionSummary }>(({ reactions }) => {
            const counts = { ...reactions.counts };
            const previous = reactions.mine;

            if (previous) {
                counts[previous] = Math.max(0, (counts[previous] ?? 1) - 1);
            }

            if (previous === type) {
                return { reactions: { counts, mine: null } };
            }

            counts[type] = (counts[type] ?? 0) + 1;

            return { reactions: { counts, mine: type } };
        })
        .put(
            react.url(props.postId),
            { type },
            { preserveScroll: true, only: ['reactions'] },
        );
}
</script>

<template>
    <div
        class="relative flex flex-wrap items-center gap-2"
        role="group"
        aria-label="Reactions"
    >
        <template v-for="option in usedOptions" :key="option.value">
            <button
                v-if="canReact"
                type="button"
                class="flex h-9 items-center gap-1.5 rounded-full border px-3 text-sm transition"
                :class="
                    reactions.mine === option.value
                        ? 'border-foreground bg-foreground/5 font-medium'
                        : 'border-border text-muted-foreground hover:border-foreground/40'
                "
                :aria-pressed="reactions.mine === option.value"
                :title="option.label"
                :data-test="`reaction-${option.value}`"
                @click="choose(option.value)"
            >
                <span aria-hidden="true">{{ option.emoji }}</span>
                <span class="sr-only">{{ option.label }}</span>
                <span>{{ reactions.counts[option.value] }}</span>
            </button>

            <span
                v-else
                class="flex h-9 items-center gap-1.5 rounded-full border border-border px-3 text-sm text-muted-foreground"
                :title="option.label"
                :data-test="`reaction-${option.value}`"
            >
                <span aria-hidden="true">{{ option.emoji }}</span>
                <span class="sr-only">{{ option.label }}</span>
                <span>{{ reactions.counts[option.value] }}</span>
            </span>
        </template>

        <div
            v-if="canReact"
            ref="picker"
            @mouseenter="openPicker"
            @mouseleave="scheduleClose"
            @focusin="openPicker"
            @keydown.escape="closePicker"
        >
            <button
                type="button"
                class="flex h-9 items-center gap-1 rounded-full border border-dashed border-border px-3 text-muted-foreground transition hover:border-foreground/40 hover:text-foreground"
                :aria-expanded="pickerOpen"
                aria-haspopup="true"
                aria-label="Add a reaction"
                title="Add a reaction"
                data-test="reaction-picker-toggle"
                @click="openPicker"
            >
                <SmilePlus class="size-4" />
            </button>

            <Transition
                enter-from-class="opacity-0 translate-y-1"
                enter-active-class="transition duration-150"
                leave-to-class="opacity-0 translate-y-1"
                leave-active-class="transition duration-100"
            >
                <div
                    v-if="pickerOpen"
                    class="absolute bottom-full left-0 z-20 pb-2"
                    data-test="reaction-picker"
                >
                    <div
                        class="flex gap-1 rounded-full border bg-background p-1 shadow-lg"
                        role="group"
                        aria-label="Choose a reaction"
                    >
                        <button
                            v-for="option in options"
                            :key="option.value"
                            type="button"
                            class="flex size-10 items-center justify-center rounded-full text-xl transition hover:scale-125 hover:bg-muted focus-visible:scale-125 focus-visible:bg-muted focus-visible:outline-none"
                            :class="
                                reactions.mine === option.value
                                    ? 'bg-foreground/10'
                                    : ''
                            "
                            :aria-pressed="reactions.mine === option.value"
                            :aria-label="option.label"
                            :title="option.label"
                            :data-test="`pick-${option.value}`"
                            @click="choose(option.value)"
                        >
                            {{ option.emoji }}
                        </button>
                    </div>
                </div>
            </Transition>
        </div>

        <Link
            v-else-if="!signedIn"
            :href="login()"
            class="flex h-9 items-center gap-1 rounded-full border border-dashed border-border px-3 text-muted-foreground hover:text-foreground"
            aria-label="Sign in to react"
            title="Sign in to react"
        >
            <SmilePlus class="size-4" />
        </Link>
    </div>
</template>
