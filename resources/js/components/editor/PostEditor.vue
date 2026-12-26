<script setup lang="ts">
import Placeholder from '@tiptap/extension-placeholder';
import StarterKit from '@tiptap/starter-kit';
import { EditorContent, useEditor } from '@tiptap/vue-3';
import type { JSONContent } from '@tiptap/vue-3';
import { BubbleMenu, FloatingMenu } from '@tiptap/vue-3/menus';
import {
    Bold,
    Code,
    Heading2,
    Heading3,
    Italic,
    Link2,
    List,
    ListOrdered,
    Minus,
    Plus,
    Quote,
    SquareCode,
    Strikethrough,
} from '@lucide/vue';
import { onBeforeUnmount, ref, watch } from 'vue';
import EditorButton from '@/components/editor/EditorButton.vue';
import { PageBreaks, showPageBreaks } from '@/components/editor/pageBreaks';

const props = defineProps<{
    content: JSONContent | null;
    /** The index of each page's first block, for the story as it is now. */
    pageStarts: number[];
}>();

const emit = defineEmits<{
    update: [content: JSONContent];
}>();

const showBlockMenu = ref(false);

const editor = useEditor({
    content: props.content ?? '',
    extensions: [
        StarterKit.configure({
            heading: { levels: [2, 3] },
            underline: false,
            link: {
                openOnClick: false,
                autolink: true,
                defaultProtocol: 'https',
                protocols: ['http', 'https', 'mailto'],
            },
        }),
        Placeholder.configure({
            placeholder: 'Tell your story…',
        }),
        PageBreaks,
    ],
    editorProps: {
        attributes: {
            class: 'story-content',
            'aria-label': 'Story body',
        },
    },
    onUpdate: ({ editor }) => emit('update', editor.getJSON()),
});

watch(
    [editor, () => props.pageStarts],
    ([editor, pageStarts]) => {
        if (editor) {
            showPageBreaks(editor, pageStarts);
        }
    },
    { immediate: true, flush: 'post' },
);

function setLink(): void {
    if (!editor.value) {
        return;
    }

    const previousUrl = editor.value.getAttributes('link').href as
        | string
        | undefined;
    const url = window.prompt('Link URL', previousUrl ?? 'https://');

    if (url === null) {
        return;
    }

    if (url.trim() === '') {
        editor.value.chain().focus().extendMarkRange('link').unsetLink().run();

        return;
    }

    editor.value
        .chain()
        .focus()
        .extendMarkRange('link')
        .setLink({ href: url.trim() })
        .run();
}

function insertBlock(command: () => void): void {
    command();
    showBlockMenu.value = false;
}

function focus(): void {
    editor.value?.commands.focus('start');
}

defineExpose({ focus });

onBeforeUnmount(() => editor.value?.destroy());
</script>

<template>
    <div class="story-editor relative">
        <BubbleMenu
            v-if="editor"
            :editor="editor"
            class="flex items-center gap-0.5 rounded-md bg-neutral-900 p-1 text-white shadow-lg dark:bg-neutral-100 dark:text-neutral-900"
        >
            <EditorButton
                label="Bold"
                :active="editor.isActive('bold')"
                @click="editor.chain().focus().toggleBold().run()"
            >
                <Bold class="size-4" />
            </EditorButton>
            <EditorButton
                label="Italic"
                :active="editor.isActive('italic')"
                @click="editor.chain().focus().toggleItalic().run()"
            >
                <Italic class="size-4" />
            </EditorButton>
            <EditorButton
                label="Strikethrough"
                :active="editor.isActive('strike')"
                @click="editor.chain().focus().toggleStrike().run()"
            >
                <Strikethrough class="size-4" />
            </EditorButton>
            <EditorButton
                label="Link"
                :active="editor.isActive('link')"
                @click="setLink"
            >
                <Link2 class="size-4" />
            </EditorButton>
            <span class="mx-1 h-5 w-px bg-white/20 dark:bg-black/20" />
            <EditorButton
                label="Big heading"
                :active="editor.isActive('heading', { level: 2 })"
                @click="
                    editor.chain().focus().toggleHeading({ level: 2 }).run()
                "
            >
                <Heading2 class="size-4" />
            </EditorButton>
            <EditorButton
                label="Small heading"
                :active="editor.isActive('heading', { level: 3 })"
                @click="
                    editor.chain().focus().toggleHeading({ level: 3 }).run()
                "
            >
                <Heading3 class="size-4" />
            </EditorButton>
            <EditorButton
                label="Quote"
                :active="editor.isActive('blockquote')"
                @click="editor.chain().focus().toggleBlockquote().run()"
            >
                <Quote class="size-4" />
            </EditorButton>
            <EditorButton
                label="Inline code"
                :active="editor.isActive('code')"
                @click="editor.chain().focus().toggleCode().run()"
            >
                <Code class="size-4" />
            </EditorButton>
        </BubbleMenu>

        <FloatingMenu
            v-if="editor"
            :editor="editor"
            :options="{ placement: 'left' }"
            class="flex items-center gap-1"
        >
            <button
                type="button"
                class="flex size-8 items-center justify-center rounded-full border border-muted-foreground/40 text-muted-foreground transition hover:border-foreground hover:text-foreground"
                :class="{ 'rotate-45': showBlockMenu }"
                aria-label="Insert block"
                @click="showBlockMenu = !showBlockMenu"
            >
                <Plus class="size-4" />
            </button>

            <div
                v-if="showBlockMenu"
                class="flex items-center gap-0.5 rounded-md border bg-background p-1 shadow-md"
            >
                <EditorButton
                    variant="light"
                    label="Big heading"
                    @click="
                        insertBlock(() =>
                            editor
                                ?.chain()
                                .focus()
                                .setHeading({ level: 2 })
                                .run(),
                        )
                    "
                >
                    <Heading2 class="size-4" />
                </EditorButton>
                <EditorButton
                    variant="light"
                    label="Bulleted list"
                    @click="
                        insertBlock(() =>
                            editor?.chain().focus().toggleBulletList().run(),
                        )
                    "
                >
                    <List class="size-4" />
                </EditorButton>
                <EditorButton
                    variant="light"
                    label="Numbered list"
                    @click="
                        insertBlock(() =>
                            editor?.chain().focus().toggleOrderedList().run(),
                        )
                    "
                >
                    <ListOrdered class="size-4" />
                </EditorButton>
                <EditorButton
                    variant="light"
                    label="Quote"
                    @click="
                        insertBlock(() =>
                            editor?.chain().focus().toggleBlockquote().run(),
                        )
                    "
                >
                    <Quote class="size-4" />
                </EditorButton>
                <EditorButton
                    variant="light"
                    label="Code block"
                    @click="
                        insertBlock(() =>
                            editor?.chain().focus().toggleCodeBlock().run(),
                        )
                    "
                >
                    <SquareCode class="size-4" />
                </EditorButton>
                <EditorButton
                    variant="light"
                    label="Divider"
                    @click="
                        insertBlock(() =>
                            editor?.chain().focus().setHorizontalRule().run(),
                        )
                    "
                >
                    <Minus class="size-4" />
                </EditorButton>
            </div>
        </FloatingMenu>

        <EditorContent :editor="editor" />
    </div>
</template>
