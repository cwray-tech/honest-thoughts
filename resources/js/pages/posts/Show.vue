<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import FollowButton from '@/components/follow/FollowButton.vue';
import ReportDialog from '@/components/ReportDialog.vue';
import CommentSection from '@/components/story/CommentSection.vue';
import ReactionBar from '@/components/story/ReactionBar.vue';
import ShareButton from '@/components/story/ShareButton.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { show as authorProfile } from '@/routes/authors';
import { store as reportPost } from '@/routes/posts/reports';
import { edit } from '@/routes/write';
import type {
    Comment,
    FollowState,
    Paginated,
    Post,
    ReactionOption,
    ReactionSummary,
    SelectOption,
} from '@/types';

const props = defineProps<{
    post: Post;
    isAuthor: boolean;
    canReport: boolean;
    canReact: boolean;
    canComment: boolean;
    commentsEnabled: boolean;
    commentsCount: number;
    reactions: ReactionSummary;
    reactionTypes: ReactionOption[];
    comments: Paginated<Comment>;
    reportReasons: SelectOption[];
    follow: FollowState | null;
}>();

const page = usePage();
const signedIn = computed(() => page.props.auth.user !== null);

const publishedOn = props.post.published_at
    ? new Intl.DateTimeFormat(undefined, { dateStyle: 'long' }).format(
          new Date(props.post.published_at),
      )
    : null;
</script>

<template>
    <Head :title="post.title">
        <meta
            v-if="post.excerpt"
            head-key="description"
            name="description"
            :content="post.excerpt"
        />
        <meta
            v-if="post.is_mature"
            head-key="rating"
            name="rating"
            content="adult"
        />
    </Head>

    <article class="mx-auto w-full max-w-[44rem] px-4 pt-12 pb-24">
        <header class="mb-10">
            <h1
                class="font-serif text-4xl leading-tight font-bold tracking-tight sm:text-5xl"
            >
                {{ post.title }}
            </h1>

            <div
                class="mt-6 flex flex-wrap items-center gap-x-3 gap-y-2 border-b pb-6 text-sm text-muted-foreground"
            >
                <Link
                    :href="authorProfile(post.author.username)"
                    class="font-medium text-foreground hover:underline"
                >
                    {{ post.author.name }}
                </Link>
                <FollowButton
                    v-if="!isAuthor"
                    :username="post.author.username"
                    :author-name="post.author.name"
                    :state="follow"
                    :signed-in="signedIn"
                    compact
                />
                <span>{{ post.reading_time_minutes }} min read</span>
                <span v-if="publishedOn">· {{ publishedOn }}</span>
                <Badge v-if="post.is_mature" variant="outline">Mature</Badge>

                <div class="ml-auto flex items-center gap-1">
                    <Button
                        v-if="isAuthor"
                        as-child
                        variant="outline"
                        size="sm"
                    >
                        <Link :href="edit(post.id)">Edit</Link>
                    </Button>
                    <ShareButton :title="post.title" :text="post.excerpt" />
                    <ReportDialog
                        v-if="canReport"
                        :action="reportPost.form(post.id)"
                        :reasons="reportReasons"
                        title="Report this story"
                    />
                </div>
            </div>
        </header>

        <!-- body_html is rendered server-side from a whitelisted Tiptap schema. -->
        <div class="story-content" v-html="post.body_html" />

        <div
            v-if="post.status === 'published'"
            class="mt-12 flex flex-wrap items-center justify-between gap-4 border-y py-4"
        >
            <ReactionBar
                :post-id="post.id"
                :reactions="reactions"
                :options="reactionTypes"
                :can-react="canReact"
                :signed-in="signedIn"
            />
            <ShareButton :title="post.title" :text="post.excerpt" />
        </div>

        <CommentSection
            v-if="post.status === 'published'"
            :post-id="post.id"
            :comments="comments"
            :comments-count="commentsCount"
            :comments-enabled="commentsEnabled"
            :can-comment="canComment"
            :signed-in="signedIn"
            :report-reasons="reportReasons"
        />
    </article>
</template>
