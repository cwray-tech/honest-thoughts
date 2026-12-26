import { Plugin, PluginKey } from '@tiptap/pm/state';
import type { Node } from '@tiptap/pm/model';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { Extension } from '@tiptap/vue-3';
import type { Editor } from '@tiptap/vue-3';

const key = new PluginKey<DecorationSet>('pageBreaks');

/**
 * Marks where readers will turn the page. The marks are only drawn: they aren't part of the story.
 */
export const PageBreaks = Extension.create({
    name: 'pageBreaks',

    addProseMirrorPlugins() {
        return [
            new Plugin<DecorationSet>({
                key,
                state: {
                    init: () => DecorationSet.empty,
                    apply(transaction, marks) {
                        const pageStarts = transaction.getMeta(key) as
                            | number[]
                            | undefined;

                        return pageStarts
                            ? drawMarks(transaction.doc, pageStarts)
                            : marks.map(transaction.mapping, transaction.doc);
                    },
                },
                props: {
                    decorations: (state) => key.getState(state),
                },
            }),
        ];
    },
});

/** `pageStarts` holds the index of each page's first top-level block. */
export function showPageBreaks(editor: Editor, pageStarts: number[]): void {
    editor.view.dispatch(
        editor.state.tr
            .setMeta(key, pageStarts)
            // Otherwise Tiptap may add an empty last paragraph, which would be saved...
            .setMeta('skipTrailingNode', true),
    );
}

function drawMarks(story: Node, pageStarts: number[]): DecorationSet {
    const marks: Decoration[] = [];

    story.forEach((_block, offset, index) => {
        const page = pageStarts.indexOf(index) + 1;

        if (page > 1) {
            marks.push(
                Decoration.widget(offset, () => pageMark(page), {
                    side: -1,
                    key: `page-${page}`,
                }),
            );
        }
    });

    return DecorationSet.create(story, marks);
}

function pageMark(page: number): HTMLElement {
    const mark = document.createElement('div');
    mark.className = 'story-page-mark';
    mark.contentEditable = 'false';
    mark.textContent = `Page ${page}`;

    return mark;
}
