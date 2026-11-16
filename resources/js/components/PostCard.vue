<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { Badge } from '@/components/ui/badge';
import { show as authorProfile } from '@/routes/authors';
import { show as showPost } from '@/routes/posts';
import type { Author, PostSummary } from '@/types';

const props = defineProps<{
    post: PostSummary;
    author: Author;
    showAuthor?: boolean;
}>();

const publishedOn = props.post.published_at
    ? new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(
          new Date(props.post.published_at),
      )
    : null;
</script>

<template>
    <article class="py-8">
        <Link
            v-if="showAuthor"
            :href="authorProfile(author.username)"
            class="mb-2 inline-block text-sm font-medium hover:underline"
        >
            {{ author.name }}
        </Link>

        <Link
            :href="showPost({ user: author.username, post: post.slug })"
            class="group block"
        >
            <h2
                class="font-sans text-2xl leading-tight font-bold tracking-tight group-hover:underline"
            >
                {{ post.title }}
            </h2>
            <p
                v-if="post.excerpt"
                class="mt-2 line-clamp-3 font-serif text-lg leading-relaxed text-muted-foreground"
            >
                {{ post.excerpt }}
            </p>
        </Link>

        <p class="mt-3 flex items-center gap-2 text-sm text-muted-foreground">
            <span v-if="publishedOn">{{ publishedOn }}</span>
            <span>· {{ post.reading_time_minutes }} min read</span>
            <Badge v-if="post.is_mature" variant="outline">Mature</Badge>
        </p>
    </article>
</template>
