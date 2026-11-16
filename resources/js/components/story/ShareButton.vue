<script setup lang="ts">
import { useClipboard } from '@vueuse/core';
import { Share2 } from '@lucide/vue';
import { toast } from 'vue-sonner';
import { Button } from '@/components/ui/button';

const props = defineProps<{
    title: string;
    text?: string | null;
}>();

const { copy } = useClipboard({ legacy: true });

/**
 * Open the device's native share sheet, falling back to copying the link.
 */
async function share(): Promise<void> {
    const data: ShareData = {
        title: props.title,
        text: props.text ?? undefined,
        url: window.location.href,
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
    await copy(window.location.href);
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
