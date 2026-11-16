<script setup lang="ts">
import { Head, InfiniteScroll } from '@inertiajs/vue3';
import PostCard from '@/components/PostCard.vue';
import type { Author, Paginated, PostSummary } from '@/types';

defineProps<{
    author: Author;
    posts: Paginated<PostSummary>;
}>();
</script>

<template>
    <Head :title="author.name" />

    <div class="mx-auto max-w-3xl px-4 py-12">
        <header class="border-b pb-8">
            <h1 class="font-serif text-4xl font-bold tracking-tight">
                {{ author.name }}
            </h1>
            <p class="mt-1 text-sm text-muted-foreground">
                @{{ author.username }}
            </p>
            <p
                v-if="author.bio"
                class="mt-4 max-w-xl whitespace-pre-line text-muted-foreground"
            >
                {{ author.bio }}
            </p>
        </header>

        <InfiniteScroll data="posts" class="divide-y">
            <PostCard
                v-for="post in posts.data"
                :key="post.id"
                :post="post"
                :author="author"
            />
        </InfiniteScroll>

        <p
            v-if="posts.data.length === 0"
            class="py-16 text-center text-muted-foreground"
        >
            No published stories yet.
        </p>
    </div>
</template>
