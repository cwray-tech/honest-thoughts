<script setup lang="ts">
import { Head, InfiniteScroll, Link, router } from '@inertiajs/vue3';
import { computed } from 'vue';
import FollowButton from '@/components/follow/FollowButton.vue';
import PostCard from '@/components/PostCard.vue';
import { following, home } from '@/routes';
import { show as authorProfile } from '@/routes/authors';
import type { Author, FollowedAuthor, Paginated, PostSummary } from '@/types';

type Tab = 'stories' | 'authors';

const props = defineProps<{
    tab: Tab;
    stories: Paginated<PostSummary & { author: Author }>;
    authors: FollowedAuthor[];
}>();

const tabs: { key: Tab; label: string }[] = [
    { key: 'stories', label: 'Stories' },
    { key: 'authors', label: 'Authors' },
];

const authorsLabel = computed(() => `Authors (${props.authors.length})`);

function switchTab(tab: Tab): void {
    router.get(
        following({ query: tab === 'stories' ? {} : { tab } }),
        {},
        { preserveScroll: true, replace: true },
    );
}
</script>

<template>
    <Head title="Following" />

    <div class="mx-auto max-w-3xl px-4 py-12">
        <h1 class="font-serif text-4xl font-bold tracking-tight">Following</h1>
        <p class="mt-2 text-muted-foreground">
            New stories from the pen names you follow. Only you can see who you
            follow.
        </p>

        <div class="mt-8 flex gap-6 border-b text-sm" role="tablist">
            <button
                v-for="item in tabs"
                :key="item.key"
                type="button"
                role="tab"
                :aria-selected="tab === item.key"
                class="-mb-px border-b-2 pb-3"
                :class="
                    tab === item.key
                        ? 'border-foreground text-foreground'
                        : 'border-transparent text-muted-foreground hover:text-foreground'
                "
                @click="switchTab(item.key)"
            >
                {{ item.key === 'authors' ? authorsLabel : item.label }}
            </button>
        </div>

        <template v-if="tab === 'stories'">
            <InfiniteScroll data="stories" class="divide-y">
                <PostCard
                    v-for="post in stories.data"
                    :key="post.id"
                    :post="post"
                    :author="post.author"
                    show-author
                />

                <template #loading>
                    <div class="space-y-3 py-8">
                        <div class="h-6 w-2/3 animate-pulse rounded bg-muted" />
                        <div
                            class="h-4 w-full animate-pulse rounded bg-muted"
                        />
                    </div>
                </template>
            </InfiniteScroll>

            <p
                v-if="stories.data.length === 0"
                class="py-16 text-center text-muted-foreground"
            >
                Follow writers you like to see their stories here.
                <Link :href="home()" class="underline underline-offset-4">
                    Find someone to read
                </Link>
            </p>
        </template>

        <template v-else>
            <ul class="divide-y">
                <li
                    v-for="author in authors"
                    :key="author.username"
                    class="flex flex-col gap-3 py-6 sm:flex-row sm:items-center sm:justify-between"
                >
                    <Link
                        :href="authorProfile(author.username)"
                        class="group min-w-0"
                    >
                        <p
                            class="font-serif text-xl font-bold break-words group-hover:underline"
                        >
                            {{ author.name }}
                        </p>
                        <p
                            v-if="author.bio"
                            class="mt-1 line-clamp-2 text-sm text-muted-foreground"
                        >
                            {{ author.bio }}
                        </p>
                    </Link>

                    <FollowButton
                        class="shrink-0"
                        :username="author.username"
                        :author-name="author.name"
                        :state="author.follow"
                        signed-in
                        :reload="['authors']"
                        compact
                    />
                </li>
            </ul>

            <p
                v-if="authors.length === 0"
                class="py-16 text-center text-muted-foreground"
            >
                You’re not following anyone yet.
                <Link :href="home()" class="underline underline-offset-4">
                    Find someone to read
                </Link>
            </p>
        </template>
    </div>
</template>
