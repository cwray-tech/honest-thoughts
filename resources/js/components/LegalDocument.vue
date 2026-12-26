<script setup lang="ts">
defineProps<{
    title: string;
    updated: string;
}>();
</script>

<template>
    <article class="mx-auto w-full max-w-[44rem] px-4 pt-12 pb-24">
        <header class="mb-10 border-b pb-6">
            <h1
                class="font-serif text-4xl leading-tight font-bold tracking-tight sm:text-5xl"
            >
                {{ title }}
            </h1>
            <p class="mt-4 text-sm text-muted-foreground">
                Last updated {{ updated }}
            </p>
        </header>

        <div class="story-content font-sans text-base">
            <slot />
        </div>
    </article>
</template>
