<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref, useId } from 'vue';
import InputError from '@/components/InputError.vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import { publish } from '@/routes/write';

const props = defineProps<{
    storyId: number;
    title: string;
    excerpt: string | null;
    shareQuote: string | null;
    isMature: boolean;
    commentsEnabled: boolean;
    isPublished: boolean;
    /** Runs before publishing, e.g. so the editor can save pending changes first. */
    beforePublish?: () => Promise<void>;
}>();

const matureId = useId();
const commentsId = useId();
const shareQuoteId = useId();
const open = ref(false);
const preparing = ref(false);

const form = useForm({
    is_mature: props.isMature,
    comments_enabled: props.commentsEnabled,
    share_quote: props.shareQuote ?? '',
});

/** The server may reject publishing because of the title or body, which are saved separately. */
const publishErrors = computed(
    () => form.errors as Partial<Record<'title' | 'body', string>>,
);

async function submit(): Promise<void> {
    preparing.value = true;

    try {
        await props.beforePublish?.();
    } finally {
        preparing.value = false;
    }

    form.submit(publish(props.storyId), {
        onSuccess: () => {
            open.value = false;
        },
    });
}
</script>

<template>
    <Dialog v-model:open="open">
        <DialogTrigger as-child>
            <slot>
                <Button
                    size="sm"
                    class="rounded-full bg-emerald-700 text-white hover:bg-emerald-800"
                    data-test="open-publish-dialog"
                >
                    {{ isPublished ? 'Update' : 'Publish' }}
                </Button>
            </slot>
        </DialogTrigger>

        <DialogContent class="sm:max-w-lg">
            <DialogHeader>
                <DialogTitle>
                    {{
                        isPublished ? 'Update your story' : 'Ready to publish?'
                    }}
                </DialogTitle>
                <DialogDescription>
                    Your story is published under your pen name only. Readers
                    never see your email or account details.
                </DialogDescription>
            </DialogHeader>

            <div class="rounded-md border bg-muted/40 p-4">
                <p class="font-serif text-lg font-bold">
                    {{ title || 'Untitled' }}
                </p>
                <p class="mt-1 line-clamp-3 text-sm text-muted-foreground">
                    {{ excerpt || 'Nothing written yet.' }}
                </p>
            </div>

            <div class="flex items-start gap-3">
                <Checkbox
                    :id="matureId"
                    v-model="form.is_mature"
                    class="mt-0.5"
                />
                <div class="grid gap-1">
                    <Label :for="matureId">Contains mature content</Label>
                    <p class="text-sm text-muted-foreground">
                        Sexual content, graphic violence, self-harm or other
                        adult themes. Mature stories are only shown to signed in
                        readers who confirm they are 18 or older.
                    </p>
                </div>
            </div>

            <div class="flex items-start gap-3">
                <Checkbox
                    :id="commentsId"
                    v-model="form.comments_enabled"
                    class="mt-0.5"
                    data-test="comments-enabled"
                />
                <div class="grid gap-1">
                    <Label :for="commentsId">Allow responses</Label>
                    <p class="text-sm text-muted-foreground">
                        Signed in readers can comment and reply under their pen
                        names.
                    </p>
                </div>
            </div>

            <div class="grid gap-2">
                <Label :for="shareQuoteId">Key quote (optional)</Label>
                <textarea
                    :id="shareQuoteId"
                    v-model="form.share_quote"
                    rows="3"
                    maxlength="280"
                    placeholder="A line from your story to feature when it's shared"
                    class="rounded-md border border-input bg-transparent px-3 py-2 font-serif text-sm shadow-xs outline-none focus-visible:ring-2 focus-visible:ring-ring/50"
                    data-test="share-quote"
                />
                <p class="text-sm text-muted-foreground">
                    Shown on the image people see when your story is shared.
                    Leave it empty to show the title instead.
                </p>
                <InputError :message="form.errors.share_quote" />
            </div>

            <InputError :message="publishErrors.title" />
            <InputError :message="publishErrors.body" />

            <DialogFooter>
                <Button
                    :disabled="form.processing || preparing"
                    class="rounded-full"
                    data-test="publish-button"
                    @click="submit"
                >
                    <Spinner v-if="form.processing || preparing" />
                    {{ isPublished ? 'Save changes' : 'Publish now' }}
                </Button>
            </DialogFooter>
        </DialogContent>
    </Dialog>
</template>
