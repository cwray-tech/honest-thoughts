<script setup lang="ts">
import { Head, InfiniteScroll, Link, router, useHttp } from '@inertiajs/vue3';
import { toast } from 'vue-sonner';
import PostCard from '@/components/PostCard.vue';
import { Button } from '@/components/ui/button';
import { home } from '@/routes';
import { show as showPage } from '@/routes/posts/pages';
import { destroy } from '@/routes/posts/reading-place';
import type { Paginated, ReadingPlace } from '@/types';

defineProps<{
    places: Paginated<ReadingPlace>;
}>();

const http = useHttp({});

function continueUrl({ post, page }: ReadingPlace): string {
    return showPage.url({ user: post.author.username, post: post.slug, page });
}

async function remove({ post }: ReadingPlace): Promise<void> {
    try {
        await http.delete(destroy.url(post.id));
    } catch {
        toast.error('That didn’t work. Please try again.');

        return;
    }

    router.reload({ only: ['places'], reset: ['places'] });
}
</script>

<template>
    <Head title="Continue reading" />

    <div class="mx-auto max-w-3xl px-4 py-12">
        <h1 class="font-serif text-4xl font-bold tracking-tight">
            Continue reading
        </h1>
        <p class="mt-2 text-muted-foreground">
            Long stories you’re in the middle of. Only you can see this list.
        </p>

        <!-- Removing a story reloads this address, which has to stay the start of the list. -->
        <InfiniteScroll data="places" preserve-url class="mt-6 divide-y">
            <div v-for="place in places.data" :key="place.post.id">
                <PostCard
                    :post="place.post"
                    :author="place.post.author"
                    show-author
                />
                <div class="-mt-4 flex flex-wrap items-center gap-2 pb-8">
                    <Button as-child size="sm" class="rounded-full">
                        <Link
                            :href="continueUrl(place)"
                            data-test="continue-reading"
                        >
                            <template v-if="place.page > 1">
                                Continue from page {{ place.page }} of
                                {{ place.pages_count }}
                            </template>
                            <template v-else>Read from the start</template>
                        </Link>
                    </Button>
                    <Button
                        variant="ghost"
                        size="sm"
                        class="text-muted-foreground"
                        :aria-label="`Remove ${place.post.title} from this list`"
                        :disabled="http.processing"
                        data-test="remove-place"
                        @click="remove(place)"
                    >
                        Remove
                    </Button>
                </div>
            </div>

            <template #loading>
                <div class="space-y-3 py-8">
                    <div class="h-6 w-2/3 animate-pulse rounded bg-muted" />
                    <div class="h-4 w-full animate-pulse rounded bg-muted" />
                </div>
            </template>
        </InfiniteScroll>

        <p
            v-if="places.data.length === 0"
            class="py-16 text-center text-muted-foreground"
        >
            When you’re partway through a long story, it waits for you here.
            <Link :href="home()" class="underline underline-offset-4">
                Find something to read
            </Link>
        </p>
    </div>
</template>
