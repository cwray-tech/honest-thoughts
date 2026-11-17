<script setup lang="ts">
import { Head, InfiniteScroll, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import FollowButton from '@/components/follow/FollowButton.vue';
import PostCard from '@/components/PostCard.vue';
import type { Author, FollowState, Paginated, PostSummary } from '@/types';

const props = defineProps<{
    author: Author;
    posts: Paginated<PostSummary>;
    followersCount: number;
    follow: FollowState | null;
}>();

const page = usePage();
const signedIn = computed(() => page.props.auth.user !== null);

const followersLabel = computed(
    () =>
        `${props.followersCount} ${props.followersCount === 1 ? 'follower' : 'followers'}`,
);
</script>

<template>
    <Head :title="author.name" />

    <div class="mx-auto max-w-3xl px-4 py-12">
        <header class="border-b pb-8">
            <div class="flex flex-wrap items-start justify-between gap-4">
                <div class="min-w-0">
                    <h1
                        class="font-serif text-4xl font-bold tracking-tight break-words"
                    >
                        {{ author.name }}
                    </h1>
                    <p class="mt-1 text-sm text-muted-foreground">
                        @{{ author.username }} · {{ followersLabel }}
                    </p>
                </div>

                <FollowButton
                    :username="author.username"
                    :author-name="author.name"
                    :state="follow"
                    :signed-in="signedIn"
                    :reload="['follow', 'followersCount']"
                />
            </div>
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
