<script setup lang="ts">
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { Eye, EyeOff, Pencil, PenLine, Send, Trash2 } from '@lucide/vue';
import { computed, ref } from 'vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import PublishDialog from '@/components/editor/PublishDialog.vue';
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
    router.visit(destroy(story.id), { preserveScroll: true });
}

function unpublishStory(story: Draft): void {
    router.visit(unpublish(story.id), { preserveScroll: true });
}
</script>

<template>
    <Head title="Your stories" />

    <div class="mx-auto w-full max-w-3xl px-4 py-8">
        <div
            class="mb-6 flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between"
        >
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

        <p v-if="tab === 'drafts'" class="mb-2 text-sm text-muted-foreground">
            Drafts are private. Only you can see them, and you never have to
            publish one. Draft previews are hidden here; open a draft to read
            it.
        </p>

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
                class="flex flex-col gap-3 py-5 sm:flex-row sm:items-start sm:justify-between sm:gap-6"
            >
                <Link :href="edit(story.id)" class="group min-w-0 flex-1">
                    <h2
                        class="line-clamp-2 font-serif text-xl leading-snug font-bold break-words group-hover:underline"
                    >
                        {{ story.title || 'Untitled story' }}
                    </h2>
                    <p
                        v-if="story.excerpt && story.status !== 'draft'"
                        class="mt-1 line-clamp-2 text-sm text-muted-foreground"
                    >
                        {{ story.excerpt }}
                    </p>
                    <p
                        class="mt-2 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted-foreground"
                    >
                        <span
                            v-if="story.published_at"
                            class="whitespace-nowrap"
                        >
                            Published {{ formatDate(story.published_at) }}
                        </span>
                        <span v-else class="whitespace-nowrap">
                            Edited {{ formatDate(story.updated_at) }}
                        </span>
                        <span class="whitespace-nowrap">
                            · {{ story.reading_time_minutes }} min read
                        </span>
                        <Badge v-if="story.is_mature" variant="outline">
                            Mature
                        </Badge>
                        <span
                            v-if="story.hidden_reason"
                            class="text-destructive"
                        >
                            Hidden: {{ story.hidden_reason }}
                        </span>
                    </p>
                </Link>

                <div
                    class="-ml-2.5 flex shrink-0 flex-wrap items-center gap-1 sm:ml-0"
                >
                    <Button as-child variant="ghost" size="sm">
                        <Link
                            :href="edit(story.id)"
                            :aria-label="`Edit ${story.title || 'untitled story'}`"
                        >
                            <Pencil />
                            Edit
                        </Link>
                    </Button>
                    <PublishDialog
                        v-if="story.status === 'draft'"
                        :story-id="story.id"
                        :title="story.title"
                        :excerpt="story.excerpt"
                        :share-quote="story.share_quote"
                        :is-mature="story.is_mature"
                        :comments-enabled="story.comments_enabled"
                        :is-published="false"
                    >
                        <Button
                            variant="ghost"
                            size="sm"
                            class="text-emerald-700 hover:text-emerald-800 dark:text-emerald-400 dark:hover:text-emerald-300"
                            data-test="publish-story"
                        >
                            <Send />
                            Publish
                        </Button>
                    </PublishDialog>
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
                            <Eye />
                            View
                        </Link>
                    </Button>
                    <ConfirmDialog
                        v-if="story.status === 'published'"
                        :title="`Unpublish “${story.title || 'Untitled story'}”?`"
                        description="It will be hidden from your profile and the feed, and links to it will stop working. Its reactions and responses are kept, and you can publish it again at any time."
                        confirm-label="Unpublish"
                        :destructive="false"
                        @confirm="unpublishStory(story)"
                    >
                        <Button
                            variant="ghost"
                            size="sm"
                            data-test="unpublish-story"
                        >
                            <EyeOff />
                            Unpublish
                        </Button>
                    </ConfirmDialog>
                    <ConfirmDialog
                        :title="`Delete “${story.title || 'Untitled story'}”?`"
                        :description="
                            story.status === 'published'
                                ? 'This removes the story from your profile and the feed. Readers will no longer be able to open it.'
                                : 'This draft will be removed from your stories.'
                        "
                        confirm-label="Delete story"
                        @confirm="deleteStory(story)"
                    >
                        <Button
                            variant="ghost"
                            size="sm"
                            class="text-destructive hover:text-destructive"
                            data-test="delete-story"
                        >
                            <Trash2 />
                            Delete
                        </Button>
                    </ConfirmDialog>
                </div>
            </li>
        </ul>
    </div>
</template>
