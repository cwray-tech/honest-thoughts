<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { onMounted, useTemplateRef } from 'vue';
import InputError from '@/components/InputError.vue';
import { Button } from '@/components/ui/button';
import { store } from '@/routes/posts/comments';

const props = withDefaults(
    defineProps<{
        postId: number;
        replyTo?: number | null;
        initialBody?: string;
        autofocus?: boolean;
    }>(),
    { replyTo: null, initialBody: '', autofocus: false },
);

const emit = defineEmits<{
    posted: [];
    cancel: [];
}>();

const textarea = useTemplateRef<HTMLTextAreaElement>('textarea');

onMounted(() => {
    if (props.autofocus && textarea.value) {
        textarea.value.focus();
        textarea.value.setSelectionRange(
            textarea.value.value.length,
            textarea.value.value.length,
        );
    }
});
</script>

<template>
    <Form
        v-bind="store.form(postId)"
        :options="{
            preserveScroll: true,
            only: ['comments', 'commentsCount'],
            reset: ['comments'],
        }"
        reset-on-success
        class="grid gap-2"
        v-slot="{ errors, processing }"
        @success="emit('posted')"
    >
        <input v-if="replyTo" type="hidden" name="reply_to" :value="replyTo" />
        <textarea
            ref="textarea"
            name="body"
            rows="3"
            maxlength="2000"
            :value="initialBody"
            :placeholder="
                replyTo ? 'Write a reply…' : 'What are your thoughts?'
            "
            :aria-label="replyTo ? 'Reply' : 'Comment'"
            class="w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-xs outline-none focus-visible:ring-2 focus-visible:ring-ring/50"
            data-test="comment-body"
        />
        <InputError :message="errors.body" />
        <InputError :message="errors.reply_to" />
        <div class="flex justify-end gap-2">
            <Button
                v-if="replyTo"
                type="button"
                variant="ghost"
                size="sm"
                @click="emit('cancel')"
            >
                Cancel
            </Button>
            <Button
                type="submit"
                size="sm"
                class="rounded-full"
                :disabled="processing"
                data-test="comment-submit"
            >
                {{ replyTo ? 'Reply' : 'Respond' }}
            </Button>
        </div>
    </Form>
</template>
