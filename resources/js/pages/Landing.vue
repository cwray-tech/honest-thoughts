<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { Bookmark } from '@lucide/vue';
import TextLink from '@/components/TextLink.vue';
import { Button } from '@/components/ui/button';
import { privacy, register } from '@/routes';

const prompts = [
    'The apology you never sent.',
    'What your job is really like.',
    'The thing everyone in your family knows and nobody says.',
    'The opinion you keep to yourself at dinner.',
];

const steps = [
    {
        title: 'Choose a pen name',
        text: 'Anything but your real one. It goes on every story and comment you publish.',
    },
    {
        title: 'Write in private',
        text: 'The editor saves as you type. Readers can’t see a draft until you publish it.',
    },
    {
        title: 'Hear back, if you want to',
        text: 'Readers can react, reply and follow your pen name. You can turn comments off on any story.',
    },
];
</script>

<template>
    <Head title="Write under a pen name" />

    <section class="border-b border-border/60">
        <div
            class="mx-auto grid max-w-5xl items-center gap-14 px-4 py-16 sm:py-24 lg:grid-cols-[1.25fr_1fr] lg:gap-16"
        >
            <div>
                <h1
                    class="font-serif text-5xl leading-[1.05] font-bold tracking-tight text-balance sm:text-6xl"
                >
                    Write what you wouldn’t sign.
                </h1>
                <p class="mt-5 max-w-md text-lg text-muted-foreground">
                    Unsign is a place to write under a pen name. Readers see
                    your words, never who you are.
                </p>
                <Button as-child size="lg" class="mt-8 rounded-full">
                    <Link :href="register()">Choose your pen name</Link>
                </Button>
            </div>

            <figure
                class="rounded-xl border p-6 sm:p-8"
                aria-label="An example story, signed with a pen name instead of a real name"
            >
                <p
                    class="font-serif text-2xl leading-snug font-bold tracking-tight sm:text-3xl"
                >
                    I was happier before the promotion
                </p>
                <p
                    class="mt-4 flex flex-wrap items-baseline gap-x-3 gap-y-1 border-b pb-5 font-serif text-lg"
                >
                    <span class="text-muted-foreground">by</span>
                    <del class="unsigned text-muted-foreground no-underline">
                        Your real name
                    </del>
                    <ins class="pen-name font-bold no-underline">Quiet Fox</ins>
                </p>
                <p
                    class="mt-5 font-serif text-lg leading-relaxed text-muted-foreground"
                >
                    Everyone at work thinks I got what I wanted. I haven’t told
                    any of them that I miss my old desk.
                </p>
            </figure>
        </div>
    </section>

    <section class="border-b border-border/60">
        <div
            class="mx-auto grid max-w-5xl gap-8 px-4 py-16 sm:py-20 lg:grid-cols-[1fr_1.25fr] lg:gap-16"
        >
            <h2
                class="font-serif text-3xl leading-tight font-bold tracking-tight text-balance sm:text-4xl"
            >
                Some things are easier to write without your name on them.
            </h2>
            <ul class="divide-y border-y font-serif text-xl leading-snug">
                <li v-for="prompt in prompts" :key="prompt" class="py-4">
                    {{ prompt }}
                </li>
            </ul>
        </div>
    </section>

    <section class="border-b border-border/60">
        <div class="mx-auto max-w-5xl px-4 py-16 sm:py-20">
            <h2
                class="font-serif text-3xl leading-tight font-bold tracking-tight sm:text-4xl"
            >
                What a pen name hides
            </h2>

            <div class="mt-10 grid gap-10 sm:grid-cols-2 sm:gap-16">
                <div>
                    <h3 class="font-semibold">Readers see</h3>
                    <ul class="mt-3 space-y-2 text-muted-foreground">
                        <li>Your pen name, username and bio</li>
                        <li>The stories and comments you publish</li>
                        <li>How many people follow you</li>
                    </ul>
                </div>
                <div>
                    <h3 class="font-semibold">Readers don’t see</h3>
                    <ul class="mt-3 space-y-2 text-muted-foreground">
                        <li>Your email address, which we don’t keep either</li>
                        <li>Your drafts</li>
                        <li>Who you follow, or which stories you react to</li>
                        <li>What you’re in the middle of reading</li>
                    </ul>
                </div>
            </div>

            <p class="mt-10 max-w-2xl text-muted-foreground">
                We don’t store your email address, only a scrambled form that
                recognizes it when you sign in. We can still see things like
                your IP address, and details in a story can give you away, so
                leave out anything that points to you. The
                <TextLink :href="privacy()">privacy policy</TextLink> has the
                rest.
            </p>
        </div>
    </section>

    <section class="border-b border-border/60">
        <div class="mx-auto max-w-5xl px-4 py-16 sm:py-20">
            <h2
                class="font-serif text-3xl leading-tight font-bold tracking-tight sm:text-4xl"
            >
                How it works
            </h2>
            <ol class="mt-10 grid gap-10 sm:grid-cols-3">
                <li v-for="step in steps" :key="step.title">
                    <h3 class="font-semibold">{{ step.title }}</h3>
                    <p class="mt-2 text-muted-foreground">{{ step.text }}</p>
                </li>
            </ol>
        </div>
    </section>

    <section class="border-b border-border/60">
        <div
            class="mx-auto grid max-w-5xl items-center gap-10 px-4 py-16 sm:py-20 lg:grid-cols-[1.25fr_1fr] lg:gap-16"
        >
            <div>
                <h2
                    class="font-serif text-3xl leading-tight font-bold tracking-tight text-balance sm:text-4xl"
                >
                    Take as long as the story needs
                </h2>
                <p class="mt-4 max-w-lg text-muted-foreground">
                    Long stories are split into pages for you, so they read like
                    a book instead of an endless scroll. Unsign bookmarks the
                    page each reader is on, so they can stop and pick it up
                    again later.
                </p>
            </div>

            <figure
                class="rounded-xl border p-6 sm:p-8"
                aria-label="An example of a long story, bookmarked at page 3 of 5"
            >
                <p
                    class="font-serif text-xl leading-snug font-bold tracking-tight"
                >
                    The year I stopped going home
                </p>
                <div class="mt-5 flex gap-1.5" aria-hidden="true">
                    <span
                        v-for="page in 5"
                        :key="page"
                        class="h-1 flex-1 rounded-full"
                        :class="page <= 3 ? 'bg-foreground' : 'bg-border'"
                    />
                </div>
                <p
                    class="mt-4 flex items-center gap-2 text-sm text-muted-foreground"
                >
                    <Bookmark class="size-4" aria-hidden="true" />
                    Continue from page 3 of 5
                </p>
            </figure>
        </div>
    </section>

    <section class="mx-auto max-w-5xl px-4 py-20 sm:py-28">
        <h2
            class="max-w-2xl font-serif text-4xl leading-[1.1] font-bold tracking-tight text-balance sm:text-5xl"
        >
            Who will you be when you write?
        </h2>
        <Button as-child size="lg" class="mt-8 rounded-full">
            <Link :href="register()">Choose your pen name</Link>
        </Button>
    </section>
</template>

<style scoped>
.unsigned {
    background: linear-gradient(currentColor, currentColor) no-repeat 0 55% /
        100% 2px;
}

@media (prefers-reduced-motion: no-preference) {
    .unsigned {
        animation: strike 500ms 500ms ease-out backwards;
    }

    .pen-name {
        animation: sign 400ms 1000ms ease-out backwards;
    }
}

@keyframes strike {
    from {
        background-size: 0 2px;
    }
}

@keyframes sign {
    from {
        opacity: 0;
    }
}
</style>
