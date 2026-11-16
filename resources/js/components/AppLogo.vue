<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import AppLogoIcon from '@/components/AppLogoIcon.vue';

const name = usePage().props.name;
</script>

<template>
    <span class="flex size-8 shrink-0 items-center justify-center">
        <AppLogoIcon class="size-7 text-sidebar-foreground" />
    </span>
    <div class="ml-1 grid flex-1 text-left text-sm">
        <span class="mb-0.5 truncate font-serif leading-tight font-bold">{{
            name
        }}</span>
    </div>
</template>
