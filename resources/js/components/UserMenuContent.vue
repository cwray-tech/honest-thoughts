<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import {
    Bookmark,
    BookOpen,
    LogOut,
    NotebookPen,
    Settings,
    ShieldCheck,
    User as UserIcon,
    Users,
} from '@lucide/vue';
import {
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
} from '@/components/ui/dropdown-menu';
import UserInfo from '@/components/UserInfo.vue';
import { dashboard, following, home, logout } from '@/routes';
import { index as reportsIndex } from '@/routes/admin/reports';
import { show as authorShow } from '@/routes/authors';
import { edit } from '@/routes/profile';
import { index as readingIndex } from '@/routes/reading';
import type { User } from '@/types';

type Props = {
    user: User;
};

const handleLogout = () => {
    router.flushAll();
};

defineProps<Props>();
</script>

<template>
    <DropdownMenuLabel class="p-0 font-normal">
        <div class="flex items-center gap-2 px-1 py-1.5 text-left text-sm">
            <UserInfo :user="user" :show-username="true" />
        </div>
    </DropdownMenuLabel>
    <DropdownMenuSeparator />
    <DropdownMenuGroup>
        <DropdownMenuItem :as-child="true">
            <Link class="block w-full cursor-pointer" :href="home()">
                <BookOpen class="mr-2 h-4 w-4" />
                Read
            </Link>
        </DropdownMenuItem>
        <DropdownMenuItem :as-child="true">
            <Link class="block w-full cursor-pointer" :href="readingIndex()">
                <Bookmark class="mr-2 h-4 w-4" />
                Continue reading
            </Link>
        </DropdownMenuItem>
        <DropdownMenuItem :as-child="true">
            <Link class="block w-full cursor-pointer" :href="following()">
                <Users class="mr-2 h-4 w-4" />
                Following
            </Link>
        </DropdownMenuItem>
        <DropdownMenuItem :as-child="true">
            <Link class="block w-full cursor-pointer" :href="dashboard()">
                <NotebookPen class="mr-2 h-4 w-4" />
                Your stories
            </Link>
        </DropdownMenuItem>
        <DropdownMenuItem :as-child="true">
            <Link
                class="block w-full cursor-pointer"
                :href="authorShow(user.username)"
            >
                <UserIcon class="mr-2 h-4 w-4" />
                Public profile
            </Link>
        </DropdownMenuItem>
        <DropdownMenuItem v-if="user.is_admin" :as-child="true">
            <Link class="block w-full cursor-pointer" :href="reportsIndex()">
                <ShieldCheck class="mr-2 h-4 w-4" />
                Moderation
            </Link>
        </DropdownMenuItem>
        <DropdownMenuItem :as-child="true">
            <Link class="block w-full cursor-pointer" :href="edit()" prefetch>
                <Settings class="mr-2 h-4 w-4" />
                Settings
            </Link>
        </DropdownMenuItem>
    </DropdownMenuGroup>
    <DropdownMenuSeparator />
    <DropdownMenuItem :as-child="true">
        <Link
            class="block w-full cursor-pointer"
            :href="logout()"
            @click="handleLogout"
            as="button"
            data-test="logout-button"
        >
            <LogOut class="mr-2 h-4 w-4" />
            Log out
        </Link>
    </DropdownMenuItem>
</template>
