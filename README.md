# Unsign

A place to write under a pen name. Readers see your words, never who you are.

![The feed, with the latest stories](.github/screenshots/feed.png)

| Read                                           | Write                                               |
| ---------------------------------------------- | --------------------------------------------------- |
| ![A story page](.github/screenshots/story.png) | ![The story editor](.github/screenshots/editor.png) |

<p align="center">
    <img src=".github/screenshots/phone-feed.png" width="260" alt="The feed on a phone in dark mode">
    <img src=".github/screenshots/phone-story.png" width="260" alt="A story on a phone in dark mode">
</p>

## What it does

- **Write** in an editor that saves as you type. Drafts stay private until you publish them.
- **Read** without an account. Email addresses are never shown to anyone, and never stored.
- **Turn pages** in long stories, which are split for you, and pick up where you left off.
- **Respond** with comments, replies and reactions, or let authors turn comments off.
- **Follow** authors and choose which ones notify you about new stories.
- **Share** stories with a preview image made from the title or a quote you pick.
- **Stay safe**: mature stories are hidden until readers opt in, and moderators handle reports.
- **Sign in** with an email address or username, two-factor codes, or a passkey.

![Your stories, with a private draft](.github/screenshots/write.png)

## Built with

[Laravel for Rust](https://laravel.com/rust), [Inertia](https://inertiajs.com), [Vue 3](https://vuejs.org) and
[Tailwind CSS](https://tailwindcss.com), with SQLite or MySQL.

## Run it locally

You need Rust 1.99 or newer and Node.js 24.

```sh
npm install
cp .env.example .env
cargo run -- key:generate
# Set EMAIL_HASH_KEY in .env to the output of: openssl rand -base64 32
cargo run -- migrate --seed
npm run dev
```

Then open <http://localhost:8000>. The seeder adds starter stories and two accounts whose password is `password`:
`quietfox`, a writer, and `moderator`, who can open the report queue. Use the seeded accounts only on your own computer.

To use MySQL, set `DATABASE_URL=mysql://user:password@127.0.0.1:3306/database` in `.env`.

## Check your changes

```sh
cargo test
cargo clippy --all-targets
cargo fmt --check
npm run types:check
npm run check
```

## Run it in production

```sh
cargo build --release
npm run build:ssr
node bootstrap/ssr/app.js
```

The last command renders pages on the server, so that search engines and link previews see their content. Keep it running
beside the app. Without it, pages are rendered in the browser.
