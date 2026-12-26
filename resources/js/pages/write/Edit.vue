<script setup lang="ts">
import { Head, Link, useHttp, usePage } from '@inertiajs/vue3';
import type { JSONContent } from '@tiptap/vue-3';
import { useDebounceFn, useTextareaAutosize } from '@vueuse/core';
import { ArrowLeft } from '@lucide/vue';
import { computed, ref, useTemplateRef, watch } from 'vue';
import PostEditor from '@/components/editor/PostEditor.vue';
import PublishDialog from '@/components/editor/PublishDialog.vue';
import { Badge } from '@/components/ui/badge';
import { Toaster } from '@/components/ui/sonner';
import { dashboard } from '@/routes';
import { show as showPost } from '@/routes/posts';
import { update } from '@/routes/write';
import type { Draft } from '@/types';

const props = defineProps<{
    story: Draft;
    pageStarts: number[];
}>();

type SaveResponse = {
    slug: string;
    excerpt: string | null;
    saved_at: string;
    page_starts: number[];
};

type SaveStatus = 'saved' | 'unsaved' | 'saving' | 'error';

const page = usePage();
const editorRef = useTemplateRef<InstanceType<typeof PostEditor>>('editor');

const http = useHttp<{ title: string; body: JSONContent | null }, SaveResponse>(
    {
        title: props.story.title,
        body: props.story.body,
    },
);

const excerpt = ref(props.story.excerpt);
const slug = ref(props.story.slug);
const pageStarts = ref(props.pageStarts);
const status = ref<SaveStatus>('saved');
let saveAgainWhenDone = false;
let bodyChanges = 0;

const { textarea: titleInput, input: title } = useTextareaAutosize({
    input: props.story.title,
});

const statusLabel = computed(
    () =>
        ({
            saved: 'Saved',
            unsaved: 'Unsaved changes',
            saving: 'Saving…',
            error: 'Not saved — retrying',
        })[status.value],
);

async function save(): Promise<void> {
    if (http.processing) {
        saveAgainWhenDone = true;

        return;
    }

    status.value = 'saving';
    const savedChanges = bodyChanges;

    try {
        const response = await http.patch(update.url(props.story.id));
        excerpt.value = response.excerpt;
        slug.value = response.slug;

        // Page starts count blocks, so they only fit the story that was saved...
        if (savedChanges === bodyChanges) {
            pageStarts.value = response.page_starts;
        }

        status.value = saveAgainWhenDone ? 'unsaved' : 'saved';
    } catch {
        status.value = 'error';
        debouncedSave();
    }

    if (saveAgainWhenDone) {
        saveAgainWhenDone = false;
        await save();
    }
}

const debouncedSave = useDebounceFn(save, 1200);

function markChanged(): void {
    status.value = 'unsaved';
    void debouncedSave();
}

watch(title, (value) => {
    http.title = value ?? '';
    markChanged();
});

function updateBody(content: JSONContent): void {
    http.body = content;
    bodyChanges++;
    markChanged();
}

async function flush(): Promise<void> {
    if (status.value !== 'saved') {
        await save();
    }
}

const isPublished = computed(() => props.story.status === 'published');
const user = computed(() => page.props.auth.user);
</script>

<template>
    <Head title="Write" />

    <div class="min-h-screen bg-background">
        <header
            class="sticky top-0 z-30 border-b border-border/60 bg-background/90 backdrop-blur"
        >
            <div
                class="mx-auto flex h-14 w-full max-w-5xl items-center justify-between gap-4 px-4"
            >
                <div class="flex min-w-0 items-center gap-3">
                    <Link
                        :href="dashboard()"
                        class="text-muted-foreground hover:text-foreground"
                        aria-label="Back to your stories"
                    >
                        <ArrowLeft class="size-5" />
                    </Link>
                    <span class="truncate text-sm text-muted-foreground">
                        {{ isPublished ? 'Published' : 'Draft' }}
                        <template v-if="user"> by {{ user.name }}</template>
                        ·
                        <span data-test="save-status">{{ statusLabel }}</span>
                    </span>
                </div>

                <div class="flex items-center gap-2">
                    <Badge
                        v-if="story.status === 'hidden'"
                        variant="destructive"
                    >
                        Hidden by moderators
                    </Badge>
                    <Link
                        v-if="isPublished && user"
                        :href="showPost({ user: user.username, post: slug })"
                        class="text-sm text-muted-foreground hover:text-foreground"
                    >
                        View
                    </Link>
                    <PublishDialog
                        v-if="story.status !== 'hidden'"
                        :story-id="story.id"
                        :title="http.title"
                        :excerpt="excerpt"
                        :share-quote="story.share_quote"
                        :is-mature="story.is_mature"
                        :comments-enabled="story.comments_enabled"
                        :is-published="isPublished"
                        :before-publish="flush"
                    />
                </div>
            </div>
        </header>

        <main class="mx-auto w-full max-w-[44rem] px-4 pt-12 pb-32">
            <p
                v-if="story.status === 'hidden'"
                class="mb-8 rounded-md border border-destructive/40 bg-destructive/5 p-4 text-sm"
            >
                A moderator hid this story
                <template v-if="story.hidden_reason">
                    ({{ story.hidden_reason }})</template
                >. You can keep editing it, but it can't be republished.
            </p>

            <textarea
                ref="titleInput"
                v-model="title"
                rows="1"
                maxlength="200"
                placeholder="Title"
                aria-label="Story title"
                class="mb-6 w-full resize-none overflow-hidden border-0 bg-transparent font-serif text-4xl leading-tight font-bold outline-none placeholder:text-muted-foreground/60 sm:text-5xl"
                @keydown.enter.prevent="editorRef?.focus()"
            />

            <PostEditor
                ref="editor"
                :content="story.body"
                :page-starts="pageStarts"
                @update="updateBody"
            />
        </main>

        <Toaster />
    </div>
</template>
