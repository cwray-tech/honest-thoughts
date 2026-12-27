<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import LegalDocument from '@/components/LegalDocument.vue';
import TextLink from '@/components/TextLink.vue';
import { terms } from '@/routes';
</script>

<template>
    <Head title="Privacy policy" />

    <LegalDocument title="Privacy policy" updated="December 26, 2026">
        <p>
            Unsign is a place to write under a pen name. This policy explains
            what we collect, who can see it, and what you can do about it. We
            don't show ads, we don't use analytics or tracking cookies, and we
            don't sell your information.
        </p>

        <h2>What we collect</h2>
        <p>
            You can read public stories without an account. If you make one, we
            store:
        </p>
        <ul>
            <li>
                <strong>Account details:</strong> your pen name, username,
                password and, if you add one, your bio. Your password is stored
                only as a hash, so we can't read it.
            </li>
            <li>
                <strong>A hash of your email address, not the address:</strong>
                it lets us recognize your address when you type it, but we can't
                turn it back into the address.
            </li>
            <li>
                <strong>Sign-in security:</strong> passkeys and two-factor
                settings, if you turn them on. Your fingerprint or face never
                leaves your device.
            </li>
            <li>
                <strong>What you write:</strong> your stories, drafts, comments
                and story settings.
            </li>
            <li>
                <strong>What you do here:</strong> reactions, the authors you
                follow, notifications, reports you send, the page you last
                opened in long stories you haven't finished, and when you
                confirmed that you are 18 or older to see mature stories.
            </li>
        </ul>
        <p>
            For everyone who visits, including people without an account, we
            store a session with an IP address, browser type and time of last
            activity. Our hosting provider may also log requests to keep the
            site running and safe.
        </p>

        <h2>What other people can see</h2>
        <ul>
            <li>
                <strong>Public:</strong> your pen name, username, bio, follower
                count, published stories and comments. Search engines and other
                sites can copy these.
            </li>
            <li>
                <strong>Counted, not named:</strong> reactions and followers. We
                show how many there are, not who they are.
            </li>
            <li>
                <strong>Not shown to other users:</strong> your drafts, the list
                of authors you follow and your place in the stories you're
                reading.
            </li>
            <li>
                <strong>Moderators:</strong> they see reported stories and
                comments, even deleted ones. The report queue doesn't show them
                who sent a report.
            </li>
        </ul>

        <h2>The limits of a pen name</h2>
        <p>
            A pen name hides your identity from readers, but not completely from
            us. We can't look up your email address, but someone with access to
            our systems who already has an address in mind could check whether
            it belongs to an account. They could also connect your IP address
            and your drafts to your pen name. The details in a story can give
            you away too, so leave out anything that would identify you or
            someone else.
        </p>
        <p>
            Your address passes through our systems when you type it. If you ask
            for a password reset, we send the email to the address you typed,
            and our email provider keeps a record of that delivery which we can
            see.
        </p>

        <h2>How we use it</h2>
        <p>We use your information to:</p>
        <ul>
            <li>run your account and publish what you choose to publish;</li>
            <li>email you a password reset link when you ask for one;</li>
            <li>show notifications from authors you follow;</li>
            <li>review reports, prevent abuse and keep the site secure;</li>
            <li>meet our legal obligations.</li>
        </ul>
        <p>
            Where the law asks for a legal basis, we rely on our contract with
            you to provide the service, our legitimate interest in keeping it
            safe, your consent for optional choices, and our legal obligations.
        </p>

        <h2>Who we share it with</h2>
        <ul>
            <li>
                <strong>Laravel Cloud</strong> hosts the site and its data in
                the United States.
            </li>
            <li>
                <strong>Resend</strong> delivers our password reset emails, so
                it receives the address you typed.
            </li>
            <li>
                <strong>Bunny Fonts</strong> serves a font, so your browser
                sends it your IP address when you visit.
            </li>
        </ul>
        <p>
            We may also share information when the law requires it, or when it's
            needed to protect someone from serious harm. If Unsign changes
            hands, your information may move to the new operator under this
            policy.
        </p>

        <h2>Cookies</h2>
        <p>
            We use cookies only to make the site work: to keep you signed in, to
            protect forms, and to remember your theme and layout. Your browser
            also keeps your theme in its local storage and, if you read without
            signing in, the page you last opened in long stories you haven't
            finished. We don't receive that list. If you choose "Remember me",
            that cookie lasts up to 400 days, or until you sign out.
        </p>

        <h2>How long we keep it</h2>
        <ul>
            <li>
                We keep your account and what you write until you delete your
                account.
            </li>
            <li>
                When you delete a story or comment, readers can no longer open
                it, but we keep a copy for handling reports until you delete
                your account.
            </li>
            <li>
                We keep your place in a long story until you reach its end or
                remove it from "Continue reading".
            </li>
            <li>
                When you delete your account, your profile, stories, drafts,
                comments, reactions, follows, reports and saved reading places
                are deleted. Replies to your comments go with them.
            </li>
            <li>
                Notifications already sent to your followers stay in their
                inboxes, with your pen name and the story's title and opening
                lines. Your own old notifications also stay in our database, but
                are no longer linked to a name or account.
            </li>
            <li>
                Sessions stop working after two hours without activity and are
                cleared out regularly. Copies in caches, logs and backups can
                last a while longer.
            </li>
        </ul>

        <h2>Your choices and rights</h2>
        <p>
            You can edit your details, or delete your account, in your profile
            settings. Depending on where you live, you may also have the right
            to get a copy of your information, correct or delete it, object to
            how we use it, or complain to your data protection authority. Email
            us and we'll help, wherever you live.
        </p>

        <h2>Children</h2>
        <p>
            Unsign isn't for children under 13, and we don't knowingly collect
            their information. If you think a child has made an account, tell us
            and we'll delete it.
        </p>

        <h2>Changes and contact</h2>
        <p>
            If we change this policy, we'll update this page and the date at the
            top. Our <TextLink :href="terms()">terms of service</TextLink> also
            apply when you use Unsign. For any privacy question, write to
            <a href="mailto:hello@unsign.live">hello@unsign.live</a>.
        </p>
    </LegalDocument>
</template>
