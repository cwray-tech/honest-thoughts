<script setup lang="ts">
import { Form, Head } from '@inertiajs/vue3';
import InputError from '@/components/InputError.vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { store } from '@/routes/mature-content';

defineProps<{
    returnTo: string | null;
    confirmed: boolean;
}>();
</script>

<template>
    <Head title="Mature content" />

    <div class="mx-auto max-w-lg px-4 py-20">
        <h1 class="font-serif text-3xl font-bold">Show mature stories</h1>

        <p v-if="confirmed" class="mt-4 text-muted-foreground">
            You've already turned on mature stories.
        </p>

        <template v-else>
            <p class="mt-4 text-muted-foreground">
                Some authors write about sex, violence, drugs, self-harm and
                other adult themes. These stories are labelled mature and hidden
                by default.
            </p>

            <Form
                v-bind="store.form()"
                class="mt-8 grid gap-6"
                v-slot="{ errors, processing }"
            >
                <input
                    v-if="returnTo"
                    type="hidden"
                    name="return_to"
                    :value="returnTo"
                />

                <div class="flex items-start gap-3">
                    <Checkbox
                        id="confirm"
                        name="confirm"
                        value="1"
                        class="mt-0.5"
                    />
                    <div class="grid gap-1">
                        <Label for="confirm">
                            I confirm I am 18 or older and want to see mature
                            stories.
                        </Label>
                        <InputError :message="errors.confirm" />
                    </div>
                </div>

                <Button
                    type="submit"
                    :disabled="processing"
                    class="w-fit rounded-full"
                    data-test="confirm-mature-content"
                >
                    Show mature stories
                </Button>
            </Form>
        </template>
    </div>
</template>
