import { useHttp } from '@inertiajs/vue3';
import { useLocalStorage } from '@vueuse/core';
import { onMounted, ref } from 'vue';
import type { Ref } from 'vue';
import { destroy, update } from '@/routes/posts/reading-place';
import type { Post } from '@/types';

type ReadingPlace = {
    /** The page to offer the reader on the story's first page. */
    pageToContinue: Ref<number | null>;
    /** Forgets the place once the reader reaches the end. */
    finish: () => Promise<void>;
};

/**
 * Remembers which page of a long story the reader has open. Signed-in readers' places are saved
 * to their account; everyone else's stay in this browser, as page numbers by story id only.
 */
export function useReadingPlace(
    post: Post,
    options: {
        signedIn: boolean;
        canKeepPlace: boolean;
        pageToContinue: number | null;
    },
): ReadingPlace {
    const pageToContinue = ref(options.pageToContinue);
    const http = useHttp({ page: post.page });
    const placesInBrowser = useLocalStorage<Record<number, number>>(
        'reading-places',
        {},
        { initOnMounted: true },
    );
    const keepsPlace =
        post.pages_count > 1 &&
        (options.signedIn ? options.canKeepPlace : post.status === 'published');
    let saved: Promise<unknown> = Promise.resolve();

    onMounted(() => {
        if (!keepsPlace) {
            return;
        }

        if (post.page > 1) {
            saved = keep();
        } else if (!options.signedIn) {
            const page = Math.min(
                Number(placesInBrowser.value[post.id]) || 1,
                post.pages_count,
            );

            pageToContinue.value = page > 1 ? page : null;
        }
    });

    async function keep(): Promise<void> {
        if (!options.signedIn) {
            placesInBrowser.value[post.id] = post.page;

            return;
        }

        await ignoringFailure(http.put(update.url(post.id)));
    }

    async function finish(): Promise<void> {
        if (!keepsPlace) {
            return;
        }

        await saved;

        if (!options.signedIn) {
            delete placesInBrowser.value[post.id];

            return;
        }

        await ignoringFailure(http.delete(destroy.url(post.id)));
    }

    return { pageToContinue, finish };
}

/** Losing a place, while offline for example, should never interrupt reading. */
async function ignoringFailure(request: Promise<unknown>): Promise<void> {
    try {
        await request;
    } catch {
        // The next page the reader opens saves their place again...
    }
}
