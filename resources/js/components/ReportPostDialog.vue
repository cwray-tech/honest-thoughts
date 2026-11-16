<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { Flag } from '@lucide/vue';
import { ref } from 'vue';
import InputError from '@/components/InputError.vue';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Label } from '@/components/ui/label';
import { store } from '@/routes/posts/reports';
import type { SelectOption } from '@/types';

defineProps<{
    postId: number;
    reasons: SelectOption[];
}>();

const open = ref(false);
</script>

<template>
    <Dialog v-model:open="open">
        <DialogTrigger as-child>
            <Button
                variant="ghost"
                size="sm"
                class="text-muted-foreground"
                data-test="report-button"
            >
                <Flag class="size-4" />
                Report
            </Button>
        </DialogTrigger>

        <DialogContent class="sm:max-w-md">
            <Form
                v-bind="store.form(postId)"
                :options="{ preserveScroll: true }"
                class="grid gap-5"
                v-slot="{ errors, processing }"
                @success="open = false"
            >
                <DialogHeader>
                    <DialogTitle>Report this story</DialogTitle>
                    <DialogDescription>
                        Reports go to moderators only. The author is never told
                        who reported them.
                    </DialogDescription>
                </DialogHeader>

                <fieldset class="grid gap-2">
                    <legend class="mb-2 text-sm font-medium">Reason</legend>
                    <label
                        v-for="(reason, index) in reasons"
                        :key="reason.value"
                        class="flex items-center gap-3 text-sm"
                    >
                        <input
                            type="radio"
                            name="reason"
                            :value="reason.value"
                            :checked="index === 0"
                            class="size-4 accent-foreground"
                        />
                        {{ reason.label }}
                    </label>
                    <InputError :message="errors.reason" />
                </fieldset>

                <div class="grid gap-2">
                    <Label for="report-details">Details (optional)</Label>
                    <textarea
                        id="report-details"
                        name="details"
                        rows="3"
                        maxlength="1000"
                        class="rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-xs outline-none focus-visible:ring-2 focus-visible:ring-ring/50"
                    />
                    <InputError :message="errors.details" />
                </div>

                <DialogFooter class="gap-2">
                    <DialogClose as-child>
                        <Button type="button" variant="ghost">Cancel</Button>
                    </DialogClose>
                    <Button type="submit" :disabled="processing">
                        Send report
                    </Button>
                </DialogFooter>
            </Form>
        </DialogContent>
    </Dialog>
</template>
