import type { JSONContent } from '@tiptap/vue-3';

export type PostStatus = 'draft' | 'published' | 'hidden';

export type Author = {
    username: string;
    name: string;
    bio: string | null;
};

export type PostSummary = {
    id: number;
    title: string;
    slug: string;
    excerpt: string | null;
    reading_time_minutes: number;
    is_mature: boolean;
    published_at: string | null;
    author?: Author;
};

export type Post = PostSummary & {
    author: Author;
    body_html: string | null;
    status: PostStatus;
};

export type Draft = {
    id: number;
    title: string;
    slug: string;
    body: JSONContent | null;
    excerpt: string | null;
    is_mature: boolean;
    status: PostStatus;
    hidden_reason: string | null;
    reading_time_minutes: number;
    published_at: string | null;
    updated_at: string | null;
};

export type Paginated<T> = {
    data: T[];
};

export type SelectOption = {
    value: string;
    label: string;
};
