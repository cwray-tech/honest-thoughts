<script setup lang="ts">
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { PenLine } from '@lucide/vue';
import { computed, ref } from 'vue';
import Heading from '@/components/Heading.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { dashboard } from '@/routes';
import { show as showPost } from '@/routes/posts';
import { destroy, edit, store, unpublish } from '@/routes/write';
import type { Draft } from '@/types';

defineOptions({
    layout: {
        breadcrumbs: [
            {
                title: 'Your stories',
                href: dashboard(),
            },
        ],
    },
});

const props = defineProps<{
    stories: Draft[];
}>();

type Tab = 'drafts' | 'published' | 'hidden';

const page = usePage();
const tab = ref<Tab>('drafts');

const grouped = computed(() => ({
    drafts: props.stories.filter((story) => story.status === 'draft'),
    published: props.stories.filter((story) => story.status === 'published'),
    hidden: props.stories.filter((story) => story.status === 'hidden'),
}));

const tabs = computed(() =>
    (['drafts', 'published', 'hidden'] as Tab[]).filter(
        (key) => key !== 'hidden' || grouped.value.hidden.length > 0,
    ),
);

const formatter = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' });

function formatDate(value: string | null): string {
    return value ? formatter.format(new Date(value)) : '';
}

function deleteStory(story: Draft): void {
    if (window.confirm(`Delete “${story.title || 'Untitled'}”?`)) {
        router.visit(destroy(story.id), { preserveScroll: true });
    }
}

function unpublishStory(story: Draft): void {
    router.visit(unpublish(story.id), { preserveScroll: true });
}
</script>

<template>
    <Head title="Your stories" />

    <div class="mx-auto w-full max-w-3xl px-4 py-8">
        <div class="mb-6 flex items-start justify-between gap-4">
            <Heading
                title="Your stories"
                description="Everything here is published under your pen name only."
            />
            <Button as-child class="rounded-full">
                <Link :href="store()" method="post" as="button">
                    <PenLine class="size-4" />
                    Write a story
                </Link>
            </Button>
        </div>

        <div class="mb-4 flex gap-6 border-b text-sm">
            <button
                v-for="key in tabs"
                :key="key"
                type="button"
                class="-mb-px border-b-2 pb-3 capitalize"
                :class="
                    tab === key
                        ? 'border-foreground text-foreground'
                        : 'border-transparent text-muted-foreground hover:text-foreground'
                "
                @click="tab = key"
            >
                {{ key }} ({{ grouped[key].length }})
            </button>
        </div>

        <p
            v-if="grouped[tab].length === 0"
            class="py-12 text-center text-muted-foreground"
        >
            {{
                tab === 'drafts'
                    ? 'No drafts yet. Start writing — no one will know it’s you.'
                    : 'Nothing published yet.'
            }}
        </p>

        <ul class="divide-y">
            <li
                v-for="story in grouped[tab]"
                :key="story.id"
                class="flex items-start justify-between gap-4 py-5"
            >
                <Link :href="edit(story.id)" class="group min-w-0 flex-1">
                    <h2
                        class="truncate font-serif text-xl font-bold group-hover:underline"
                    >
                        {{ story.title || 'Untitled story' }}
                    </h2>
                    <p
                        v-if="story.excerpt"
                        class="mt-1 line-clamp-2 text-sm text-muted-foreground"
                    >
                        {{ story.excerpt }}
                    </p>
                    <p
                        class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"
                    >
                        <span v-if="story.published_at">
                            Published {{ formatDate(story.published_at) }}
                        </span>
                        <span v-else
                            >Edited {{ formatDate(story.updated_at) }}</span
                        >
                        · {{ story.reading_time_minutes }} min read
                        <Badge v-if="story.is_mature" variant="outline"
                            >Mature</Badge
                        >
                        <span
                            v-if="story.hidden_reason"
                            class="text-destructive"
                        >
                            Hidden: {{ story.hidden_reason }}
                        </span>
                    </p>
                </Link>

                <div class="flex shrink-0 items-center gap-1">
                    <Button
                        v-if="
                            story.status === 'published' && page.props.auth.user
                        "
                        as-child
                        variant="ghost"
                        size="sm"
                    >
                        <Link
                            :href="
                                showPost({
                                    user: page.props.auth.user.username,
                                    post: story.slug,
                                })
                            "
                        >
                            View
                        </Link>
                    </Button>
                    <Button
                        v-if="story.status === 'published'"
                        variant="ghost"
                        size="sm"
                        @click="unpublishStory(story)"
                    >
                        Unpublish
                    </Button>
                    <Button
                        variant="ghost"
                        size="sm"
                        class="text-destructive"
                        @click="deleteStory(story)"
                    >
                        Delete
                    </Button>
                </div>
            </li>
        </ul>
    </div>
</template>
