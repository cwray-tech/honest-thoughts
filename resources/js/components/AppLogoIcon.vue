<script setup lang="ts">
import type { HTMLAttributes } from 'vue';
import { useId } from 'vue';

defineOptions({
    inheritAttrs: false,
});

type Props = {
    className?: HTMLAttributes['class'];
};

defineProps<Props>();

/**
 * The quote marks are cut out of the bubble, so the logo takes the current
 * text colour and shows whatever is behind it through the quotes.
 */
const maskId = `logo-quotes-${useId()}`;
</script>

<template>
    <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 64 64"
        role="img"
        aria-label="Honest Thoughts"
        :class="className"
        v-bind="$attrs"
    >
        <mask :id="maskId">
            <rect width="64" height="64" fill="white" />
            <g fill="black">
                <circle cx="24" cy="33" r="6" />
                <path
                    d="M18.3 31.6C18.3 24.6 21.8 19.7 27.6 16.9l1.4 2.4c-3.7 2.4-5.4 5.1-5.4 7.9Z"
                />
                <circle cx="40" cy="33" r="6" />
                <path
                    d="M34.3 31.6C34.3 24.6 37.8 19.7 43.6 16.9l1.4 2.4c-3.7 2.4-5.4 5.1-5.4 7.9Z"
                />
            </g>
        </mask>
        <path
            fill="currentColor"
            :mask="`url(#${maskId})`"
            d="M20 7h24c7.7 0 14 6.3 14 14v12c0 7.7-6.3 14-14 14H27.5l-11.2 9.2c-1.3 1.1-3.3.1-3.1-1.6l.9-8.2C9.6 44 6 38.9 6 33V21C6 13.3 12.3 7 20 7Z"
        />
    </svg>
</template>
