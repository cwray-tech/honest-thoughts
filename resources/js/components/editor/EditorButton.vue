<script setup lang="ts">
withDefaults(
    defineProps<{
        label: string;
        active?: boolean;
        variant?: 'dark' | 'light';
    }>(),
    {
        active: false,
        variant: 'dark',
    },
);

defineEmits<{
    click: [];
}>();
</script>

<template>
    <button
        type="button"
        :title="label"
        :aria-label="label"
        :aria-pressed="active"
        class="flex size-8 items-center justify-center rounded transition"
        :class="
            variant === 'dark'
                ? active
                    ? 'text-emerald-300 dark:text-emerald-700'
                    : 'opacity-80 hover:opacity-100'
                : 'text-muted-foreground hover:bg-muted hover:text-foreground'
        "
        @mousedown.prevent
        @click="$emit('click')"
    >
        <slot />
    </button>
</template>
