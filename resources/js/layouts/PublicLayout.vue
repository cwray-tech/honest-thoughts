<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { PenLine } from '@lucide/vue';
import { computed } from 'vue';
import AppLogoIcon from '@/components/AppLogoIcon.vue';
import GitHubIcon from '@/components/GitHubIcon.vue';
import NotificationBell from '@/components/NotificationBell.vue';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Toaster } from '@/components/ui/sonner';
import UserMenuContent from '@/components/UserMenuContent.vue';
import { getInitials } from '@/composables/useInitials';
import { home, login, privacy, register, terms } from '@/routes';
import { store as startStory } from '@/routes/write';

const page = usePage();
const user = computed(() => page.props.auth.user);
</script>

<template>
    <div class="flex min-h-screen flex-col bg-background">
        <header
            class="sticky top-0 z-30 border-b border-border/60 bg-background/90 backdrop-blur"
        >
            <div
                class="mx-auto flex h-14 w-full max-w-5xl items-center justify-between gap-4 px-4"
            >
                <Link
                    :href="home()"
                    class="flex min-w-0 items-center gap-1.5 font-serif text-lg font-bold tracking-tight sm:gap-2 sm:text-xl"
                >
                    <AppLogoIcon
                        class="size-6 shrink-0 sm:size-7"
                        aria-hidden="true"
                    />
                    <span class="truncate">{{ page.props.name }}</span>
                </Link>

                <nav class="flex items-center gap-2">
                    <template v-if="user">
                        <Button
                            as-child
                            variant="ghost"
                            size="sm"
                            class="text-muted-foreground"
                        >
                            <Link
                                :href="startStory()"
                                method="post"
                                as="button"
                                data-test="write-button"
                            >
                                <PenLine class="size-4" />
                                Write
                            </Link>
                        </Button>

                        <NotificationBell />

                        <DropdownMenu>
                            <DropdownMenuTrigger as-child>
                                <Button
                                    variant="ghost"
                                    size="icon"
                                    class="rounded-full"
                                    aria-label="Account menu"
                                >
                                    <Avatar class="size-8 rounded-full">
                                        <AvatarFallback
                                            class="bg-neutral-200 text-xs font-semibold dark:bg-neutral-700"
                                        >
                                            {{ getInitials(user.name) }}
                                        </AvatarFallback>
                                    </Avatar>
                                </Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end" class="w-60">
                                <UserMenuContent :user="user" />
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </template>

                    <template v-else>
                        <Button as-child variant="ghost" size="sm">
                            <Link :href="login()">Sign in</Link>
                        </Button>
                        <Button as-child size="sm" class="rounded-full">
                            <Link :href="register()">Start writing</Link>
                        </Button>
                    </template>
                </nav>
            </div>
        </header>

        <main class="flex-1">
            <slot />
        </main>

        <footer
            class="border-t border-border/60 py-8 text-sm text-muted-foreground"
        >
            <div
                class="mx-auto flex w-full max-w-5xl items-center justify-between gap-4 px-4"
            >
                <nav aria-label="Legal" class="flex items-center gap-5">
                    <Link :href="terms()" class="hover:text-foreground">
                        Terms
                    </Link>
                    <Link :href="privacy()" class="hover:text-foreground">
                        Privacy
                    </Link>
                </nav>
                <p class="hidden sm:block">
                    Write honestly. Your name stays yours.
                </p>
                <a
                    href="https://github.com/cwray-tech/unsign"
                    target="_blank"
                    rel="noopener noreferrer"
                    aria-label="Unsign on GitHub"
                    class="-m-2 p-2 hover:text-foreground"
                >
                    <GitHubIcon class="size-5" />
                </a>
            </div>
        </footer>

        <Toaster />
    </div>
</template>
