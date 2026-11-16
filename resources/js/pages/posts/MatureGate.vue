<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import { ShieldAlert } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/ui/button';
import { home, login, register } from '@/routes';
import { show as authorProfile } from '@/routes/authors';
import { show as matureContent } from '@/routes/mature-content';
import type { Author } from '@/types';

defineProps<{
    author: Author;
}>();

const page = usePage();
const user = computed(() => page.props.auth.user);
const returnTo = computed(() => page.url);
</script>

<template>
    <Head title="Mature content" />

    <div class="mx-auto max-w-lg px-4 py-24 text-center">
        <ShieldAlert class="mx-auto size-10 text-muted-foreground" />
        <h1 class="mt-6 font-serif text-3xl font-bold">
            This story is marked mature
        </h1>
        <p class="mt-3 text-muted-foreground">
            <Link
                :href="authorProfile(author.username)"
                class="font-medium text-foreground hover:underline"
            >
                {{ author.name }}
            </Link>
            labelled this story as containing adult themes. It's only shown to
            signed in readers who have confirmed they are 18 or older.
        </p>

        <div class="mt-8 flex flex-wrap justify-center gap-3">
            <template v-if="user">
                <Button as-child class="rounded-full">
                    <Link
                        :href="
                            matureContent({ query: { return_to: returnTo } })
                        "
                    >
                        I'm 18 or older
                    </Link>
                </Button>
            </template>
            <template v-else>
                <Button as-child class="rounded-full">
                    <Link :href="login()">Sign in to continue</Link>
                </Button>
                <Button as-child variant="outline" class="rounded-full">
                    <Link :href="register()">Create an account</Link>
                </Button>
            </template>
            <Button as-child variant="ghost" class="rounded-full">
                <Link :href="home()">Back to stories</Link>
            </Button>
        </div>
    </div>
</template>
