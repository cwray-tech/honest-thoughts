<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import ReportPostDialog from '@/components/ReportPostDialog.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { show as authorProfile } from '@/routes/authors';
import { edit } from '@/routes/write';
import type { Post, SelectOption } from '@/types';

const props = defineProps<{
    post: Post;
    isAuthor: boolean;
    canReport: boolean;
    reportReasons: SelectOption[];
}>();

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
                <span>· {{ post.reading_time_minutes }} min read</span>
                <span v-if="publishedOn">· {{ publishedOn }}</span>
                <Badge v-if="post.is_mature" variant="outline">Mature</Badge>

                <div class="ml-auto flex items-center gap-2">
                    <Button
                        v-if="isAuthor"
                        as-child
                        variant="outline"
                        size="sm"
                    >
                        <Link :href="edit(post.id)">Edit</Link>
                    </Button>
                    <ReportPostDialog
                        v-if="canReport"
                        :post-id="post.id"
                        :reasons="reportReasons"
                    />
                </div>
            </div>
        </header>

        <!-- body_html is rendered server-side from a whitelisted Tiptap schema. -->
        <div class="story-content" v-html="post.body_html" />
    </article>
</template>
