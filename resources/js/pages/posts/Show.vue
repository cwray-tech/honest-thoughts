<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import { useIntersectionObserver } from '@vueuse/core';
import { computed, useTemplateRef } from 'vue';
import FollowButton from '@/components/follow/FollowButton.vue';
import ReportDialog from '@/components/ReportDialog.vue';
import CommentSection from '@/components/story/CommentSection.vue';
import ReactionBar from '@/components/story/ReactionBar.vue';
import ShareButton from '@/components/story/ShareButton.vue';
import StoryPageNav from '@/components/story/StoryPageNav.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { RESPOND_ID, useReadingPlace } from '@/composables/useReadingPlace';
import { show as authorProfile } from '@/routes/authors';
import { show as showPost } from '@/routes/posts';
import { show as showPage } from '@/routes/posts/pages';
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
    canKeepPlace: boolean;
    pageToContinue: number | null;
    commentsEnabled: boolean;
    commentsCount: number;
    /** Readers respond on the last page, so the earlier ones don't get these. */
    reactions?: ReactionSummary;
    reactionTypes?: ReactionOption[];
    comments?: Paginated<Comment>;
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

const isPaged = props.post.pages_count > 1;
const isLastPage = props.post.page === props.post.pages_count;
const title =
    props.post.page > 1
        ? `${props.post.title} (page ${props.post.page} of ${props.post.pages_count})`
        : props.post.title;

/** Shared links to a long story start at its beginning, not at the page that is open. */
const sharedPath = isPaged
    ? showPost.url({ user: props.post.author.username, post: props.post.slug })
    : undefined;

const { pageToContinue: savedPage, finish } = useReadingPlace(props.post, {
    signedIn: signedIn.value,
    canKeepPlace: props.canKeepPlace,
    pageToContinue: props.pageToContinue,
});

const { stop: stopWatchingEnd } = useIntersectionObserver(
    useTemplateRef<HTMLElement>('end'),
    ([end]) => {
        if (end?.isIntersecting) {
            stopWatchingEnd();
            finish();
        }
    },
);
</script>

<template>
    <Head :title="title">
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
                class="font-serif leading-tight font-bold tracking-tight"
                :class="
                    post.page === 1
                        ? 'text-4xl sm:text-5xl'
                        : 'text-2xl sm:text-3xl'
                "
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
                    <ShareButton
                        :title="post.title"
                        :text="post.excerpt"
                        :path="sharedPath"
                    />
                    <ReportDialog
                        v-if="canReport"
                        :action="reportPost.form(post.id)"
                        :reasons="reportReasons"
                        title="Report this story"
                    />
                </div>
            </div>
        </header>

        <div
            v-if="savedPage"
            class="mb-10 flex flex-wrap items-center justify-between gap-3 rounded-md bg-muted/50 p-4 text-sm"
            data-test="continue-story"
        >
            <span class="text-muted-foreground">
                You were on page {{ savedPage }} of {{ post.pages_count }}.
            </span>
            <Button as-child size="sm" class="rounded-full">
                <Link
                    :href="
                        showPage({
                            user: post.author.username,
                            post: post.slug,
                            page: savedPage,
                        })
                    "
                >
                    Continue from page {{ savedPage }}
                </Link>
            </Button>
        </div>

        <p
            v-if="isPaged"
            id="story-page-heading"
            tabindex="-1"
            class="mb-6 text-sm text-muted-foreground outline-none"
        >
            Page {{ post.page }} of {{ post.pages_count }}
        </p>

        <!-- body_html is rendered server-side from a whitelisted Tiptap schema. -->
        <div class="story-content" v-html="post.body_html" />
        <div v-if="isPaged && isLastPage" ref="end" />

        <StoryPageNav
            v-if="isPaged"
            :post="post"
            :comments-count="commentsCount"
            :comments-enabled="commentsEnabled"
        />

        <div
            v-if="post.status === 'published' && reactions && reactionTypes"
            :id="RESPOND_ID"
            tabindex="-1"
            class="mt-12 flex scroll-mt-24 flex-wrap items-center justify-between gap-4 border-y py-4 outline-none"
        >
            <ReactionBar
                :post-id="post.id"
                :reactions="reactions"
                :options="reactionTypes"
                :can-react="canReact"
                :signed-in="signedIn"
            />
            <ShareButton
                :title="post.title"
                :text="post.excerpt"
                :path="sharedPath"
            />
        </div>

        <CommentSection
            v-if="post.status === 'published' && comments"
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
