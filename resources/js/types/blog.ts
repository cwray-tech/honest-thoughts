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
    comments_count?: number;
    reactions_count?: number;
};

export type ReactionType =
    | 'love'
    | 'funny'
    | 'wow'
    | 'sad'
    | 'angry'
    | 'grateful';

export type ReactionOption = {
    value: ReactionType;
    label: string;
    emoji: string;
};

export type ReactionSummary = {
    counts: Partial<Record<ReactionType, number>>;
    mine: ReactionType | null;
};

export type Comment = {
    id: number;
    body: string | null;
    is_removed: boolean;
    author: Author | null;
    is_post_author: boolean;
    created_at: string;
    can_delete: boolean;
    can_report: boolean;
    replies?: Comment[];
};

export type Post = PostSummary & {
    author: Author;
    /** Only this page of the story. */
    body_html: string | null;
    page: number;
    pages_count: number;
    status: PostStatus;
};

export type ReadingPlace = {
    post: PostSummary & { author: Author };
    page: number;
    pages_count: number;
};

export type Draft = {
    id: number;
    title: string;
    slug: string;
    body: JSONContent | null;
    excerpt: string | null;
    share_quote: string | null;
    is_mature: boolean;
    comments_enabled: boolean;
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

export type FollowState = {
    following: boolean;
    notify: boolean;
};

export type FollowedAuthor = Author & {
    follow: FollowState;
};

export type StoryNotification = {
    id: string;
    data: {
        post_id: number;
        title: string;
        excerpt: string | null;
        slug: string;
        author: Pick<Author, 'name' | 'username'>;
    };
    read_at: string | null;
    created_at: string | null;
};
