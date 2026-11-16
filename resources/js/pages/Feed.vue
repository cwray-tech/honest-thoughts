<script setup lang="ts">
import { Head, InfiniteScroll, Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import PostCard from '@/components/PostCard.vue';
import { show as matureContent } from '@/routes/mature-content';
import type { Author, Paginated, PostSummary } from '@/types';

defineProps<{
    posts: Paginated<PostSummary & { author: Author }>;
}>();

const page = usePage();
const user = computed(() => page.props.auth.user);
</script>

<template>
    <Head title="Honest stories, anonymously told" />

    <section class="border-b border-border/60">
        <div class="mx-auto max-w-3xl px-4 py-16 sm:py-20">
            <h1
                class="font-serif text-5xl leading-[1.05] font-bold tracking-tight sm:text-6xl"
            >
                Say what you really think.
            </h1>
            <p class="mt-5 max-w-xl text-lg text-muted-foreground">
                A place to write under a pen name. Readers see your words, never
                who you are.
            </p>
        </div>
    </section>

    <div class="mx-auto max-w-3xl px-4 pb-16">
        <p
            v-if="user && !user.mature_content_confirmed_at"
            class="mt-6 text-sm text-muted-foreground"
        >
            Mature stories are hidden.
            <Link
                :href="matureContent({ query: { return_to: '/' } })"
                class="underline underline-offset-4"
            >
                Show them
            </Link>
        </p>

        <InfiniteScroll data="posts" class="divide-y">
            <PostCard
                v-for="post in posts.data"
                :key="post.id"
                :post="post"
                :author="post.author"
                show-author
            />

            <template #loading>
                <div class="space-y-3 py-8">
                    <div class="h-6 w-2/3 animate-pulse rounded bg-muted" />
                    <div class="h-4 w-full animate-pulse rounded bg-muted" />
                </div>
            </template>
        </InfiniteScroll>

        <p
            v-if="posts.data.length === 0"
            class="py-16 text-center text-muted-foreground"
        >
            No stories yet. Be the first to write one.
        </p>
    </div>
</template>
