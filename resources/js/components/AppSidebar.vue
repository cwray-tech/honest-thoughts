<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { Bell, BookOpen, NotebookPen, ShieldCheck, Users } from '@lucide/vue';
import { computed } from 'vue';
import AppLogo from '@/components/AppLogo.vue';
import NavMain from '@/components/NavMain.vue';
import NavUser from '@/components/NavUser.vue';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import { dashboard, following, home } from '@/routes';
import { index as reportsIndex } from '@/routes/admin/reports';
import { index as notificationsIndex } from '@/routes/notifications';
import type { NavItem } from '@/types';

const page = usePage();

const mainNavItems = computed<NavItem[]>(() => [
    {
        title: 'Your stories',
        href: dashboard(),
        icon: NotebookPen,
    },
    {
        title: 'Read',
        href: home(),
        icon: BookOpen,
    },
    {
        title: 'Following',
        href: following(),
        icon: Users,
    },
    {
        title: page.props.notifications.unread_count
            ? `Notifications (${page.props.notifications.unread_count})`
            : 'Notifications',
        href: notificationsIndex(),
        icon: Bell,
    },
    ...(page.props.auth.user?.is_admin
        ? [
              {
                  title: 'Moderation',
                  href: reportsIndex(),
                  icon: ShieldCheck,
              },
          ]
        : []),
]);
</script>

<template>
    <Sidebar collapsible="icon" variant="inset">
        <SidebarHeader>
            <SidebarMenu>
                <SidebarMenuItem>
                    <SidebarMenuButton size="lg" as-child>
                        <Link :href="dashboard()">
                            <AppLogo />
                        </Link>
                    </SidebarMenuButton>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarHeader>

        <SidebarContent>
            <NavMain :items="mainNavItems" />
        </SidebarContent>

        <SidebarFooter>
            <NavUser />
        </SidebarFooter>
    </Sidebar>
    <slot />
</template>
