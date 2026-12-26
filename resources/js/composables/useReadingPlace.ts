import { useHttp } from '@inertiajs/vue3';
import { useLocalStorage } from '@vueuse/core';
import { onMounted, ref } from 'vue';
import type { Ref } from 'vue';
import { destroy, update } from '@/routes/posts/reading-place';
import type { Post } from '@/types';

/** Where readers land when they skip the story to respond to it. */
export const RESPOND_ID = 'respond';

/** Every page's requests wait here for their turn, so the last page opened is the one saved. */
let requests: Promise<void> = Promise.resolve();

type ReadingPlace = {
    /** The page to offer the reader on the story's first page. */
    pageToContinue: Ref<number | null>;
    /** Forgets the place once the reader reaches the end. */
    finish: () => void;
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
    let keepsPlace =
        post.pages_count > 1 &&
        (options.signedIn ? options.canKeepPlace : post.status === 'published');

    onMounted(() => {
        // Skipping ahead to respond isn't reading, so the place stays where it was...
        if (window.location.hash === `#${RESPOND_ID}`) {
            keepsPlace = false;
        }

        if (!keepsPlace) {
            return;
        }

        if (post.page > 1) {
            keep();
        } else if (!options.signedIn) {
            const page = Math.min(
                Number(placesInBrowser.value[post.id]) || 1,
                post.pages_count,
            );

            pageToContinue.value = page > 1 ? page : null;
        }
    });

    function keep(): void {
        if (!options.signedIn) {
            placesInBrowser.value[post.id] = post.page;

            return;
        }

        inTurn(() => http.put(update.url(post.id)));
    }

    function finish(): void {
        if (!keepsPlace) {
            return;
        }

        if (!options.signedIn) {
            delete placesInBrowser.value[post.id];

            return;
        }

        inTurn(() => http.delete(destroy.url(post.id)));
    }

    return { pageToContinue, finish };
}

/** Losing a place, while offline for example, should never interrupt reading. */
function inTurn(request: () => Promise<unknown>): void {
    requests = requests.then(request).then(
        () => undefined,
        // The next page the reader opens saves their place again...
        () => undefined,
    );
}
