<script setup lang="ts">
import { useClipboard } from '@vueuse/core';
import { Share2 } from '@lucide/vue';
import { toast } from 'vue-sonner';
import { Button } from '@/components/ui/button';

const props = defineProps<{
    title: string;
    text?: string | null;
    /** The path to share, when it isn't the page that is open. */
    path?: string;
}>();

const { copy } = useClipboard({ legacy: true });

function link(): string {
    return new URL(props.path ?? window.location.href, window.location.origin)
        .href;
}

/**
 * Open the device's native share sheet, falling back to copying the link.
 */
async function share(): Promise<void> {
    const data: ShareData = {
        title: props.title,
        text: props.text ?? undefined,
        url: link(),
    };

    if (
        typeof navigator.share === 'function' &&
        (navigator.canShare?.(data) ?? true)
    ) {
        try {
            await navigator.share(data);
        } catch (error) {
            if ((error as DOMException).name !== 'AbortError') {
                await copyLink();
            }
        }

        return;
    }

    await copyLink();
}

async function copyLink(): Promise<void> {
    await copy(link());
    toast.success('Link copied');
}
</script>

<template>
    <Button
        variant="ghost"
        size="sm"
        class="text-muted-foreground"
        data-test="share-button"
        @click="share"
    >
        <Share2 class="size-4" />
        Share
    </Button>
</template>
