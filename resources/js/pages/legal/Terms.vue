<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import LegalDocument from '@/components/LegalDocument.vue';
import TextLink from '@/components/TextLink.vue';
import { privacy } from '@/routes';
</script>

<template>
    <Head title="Terms of service" />

    <LegalDocument title="Terms of service" updated="December 26, 2026">
        <p>
            These terms are the agreement between you and the operator of Unsign
            ("we" or "us"). By using Unsign, you agree to them. If you don't
            agree, please don't use the site.
        </p>

        <h2>Your account</h2>
        <ul>
            <li>
                You must be at least 13 to use Unsign, or older if your country
                requires it. You must be 18 or older to view mature stories.
            </li>
            <li>
                Use an email address you control. It's how you recover your
                account.
            </li>
            <li>
                Keep your sign-in details safe. You're responsible for what
                happens under your account.
            </li>
            <li>
                A pen name is welcome. Pretending to be a real person or
                organization is not.
            </li>
        </ul>

        <h2>Your writing stays yours</h2>
        <p>
            You own what you write. To run the site, we need your permission to
            use it: you give us a worldwide, non-exclusive, royalty-free license
            to store, copy, format and display your stories, comments and
            profile on Unsign, and to make previews and share images of them.
            The license ends when you delete the content or your account, except
            for the copies described in our
            <TextLink :href="privacy()">privacy policy</TextLink>.
        </p>
        <p>
            Only post what you have the right to post. You're responsible for
            what you publish, including under a pen name.
        </p>

        <h2>What isn't allowed</h2>
        <p>Don't use Unsign to:</p>
        <ul>
            <li>post anything illegal, or help others break the law;</li>
            <li>post sexual content involving anyone under 18;</li>
            <li>
                harass or threaten people, or encourage violence or self-harm;
            </li>
            <li>
                reveal someone's identity or private details without their
                consent;
            </li>
            <li>publish false statements that damage a real person;</li>
            <li>copy other people's work without permission;</li>
            <li>send spam, scams or malware;</li>
            <li>
                break into, overload or scrape the site, or get around its
                limits.
            </li>
        </ul>

        <h2>Mature stories</h2>
        <p>
            You may write about sex, violence, drugs, self-harm and other adult
            themes, as long as you follow the rules above and label the story as
            mature. We may add the label if it's missing.
        </p>

        <h2>Reports and moderation</h2>
        <p>
            Readers with an account can report a story or comment from its page.
            We may hide or label content, or suspend or close accounts, when we
            believe these terms were broken or someone could be harmed. We don't
            review everything before it's published, and we can't promise to act
            on every report. If you think we got it wrong, email us.
        </p>
        <p>
            If something here infringes your copyright, email us a link to it, a
            description of your work, your contact details and a statement that
            you own the work or act for its owner.
        </p>

        <h2>Ending your account</h2>
        <p>
            You can delete your account at any time in your profile settings.
            This can't be undone. The terms that by their nature should
            continue, such as those about responsibility for content and limits
            on liability, still apply afterwards.
        </p>

        <h2>No guarantees</h2>
        <p>
            Unsign is provided "as is". We don't promise that it will always be
            available, secure or free of errors, that your writing will never be
            lost, or that nobody will ever work out who is behind a pen name.
            Keep your own copy of anything that matters to you. Stories are the
            views of their authors, not ours, and they aren't professional
            advice.
        </p>

        <h2>Limits on liability</h2>
        <p>
            As far as the law allows, we aren't liable for indirect or
            consequential losses, or for lost data, profits or reputation, that
            come from using Unsign. Nothing in these terms limits liability or
            consumer rights that can't be limited by law.
        </p>

        <h2>Changes and contact</h2>
        <p>
            We may change the site or these terms. If we change the terms, we'll
            update this page and the date at the top, and the new terms apply
            from then on. If part of these terms can't be enforced, the rest
            still applies. Questions? Write to
            <a href="mailto:hello@unsign.live">hello@unsign.live</a>.
        </p>
    </LegalDocument>
</template>
