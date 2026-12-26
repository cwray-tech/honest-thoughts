<?php

/**
 * Regenerates the fixtures in this directory from the PHP version of this app, which it only reads.
 * That version was replaced after commit 86c39a7, so check that commit out in another folder first:
 *
 *     git worktree add ../php-version 86c39a7
 *     php tests/fixtures/generate.php ../php-version
 *
 * - php-app.sqlite: a database migrated and seeded by the PHP app, with made-up people.
 * - rendered-stories.json: what the PHP RenderPostBody returns for each document.
 */

use App\Actions\Posts\RenderPostBody;
use App\Enums\PostStatus;
use App\Models\Comment;
use App\Models\Post;
use App\Models\User;
use Illuminate\Contracts\Console\Kernel;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;

$phpApp = realpath($argv[1] ?? '') ?: exit("Pass the path of the PHP app.\n");
$database = __DIR__.DIRECTORY_SEPARATOR.'php-app.sqlite';

if (is_file($phpApp.'/bootstrap/cache/config.php')) {
    exit("The PHP app's config is cached, so it would ignore the temporary database.\n");
}

$environment = [
    'APP_ENV' => 'local',
    'APP_KEY' => 'base64:'.base64_encode('prototype-only-key-not-a-secret!'),
    'APP_URL' => 'http://localhost:8000',
    'DB_CONNECTION' => 'sqlite',
    'DB_DATABASE' => $database,
    'DB_URL' => '',
    'CACHE_STORE' => 'array',
    'SESSION_DRIVER' => 'array',
    'QUEUE_CONNECTION' => 'sync',
    'MAIL_MAILER' => 'array',
    'LOG_CHANNEL' => 'stderr',
    'BCRYPT_ROUNDS' => '4',
];

foreach ($environment as $name => $value) {
    putenv("$name=$value");
    $_ENV[$name] = $_SERVER[$name] = $value;
}

file_put_contents($database, '');

require $phpApp.'/vendor/autoload.php';
$app = require $phpApp.'/bootstrap/app.php';
$app->make(Kernel::class)->bootstrap();

if (realpath(DB::connection()->getDatabaseName()) !== realpath($database)) {
    exit('Refusing to touch '.DB::connection()->getDatabaseName()."\n");
}

Artisan::call('migrate', ['--force' => true]);
Artisan::call('db:seed', ['--force' => true]);

$fox = User::where('username', 'quietfox')->firstOrFail();
$moderator = User::where('username', 'moderator')->firstOrFail();

$moderator->forceFill([
    'two_factor_secret' => encrypt('JBSWY3DPEHPK3PXP'),
    'two_factor_recovery_codes' => encrypt(json_encode(['recovery-code-one', 'recovery-code-two'])),
    'two_factor_confirmed_at' => now(),
])->save();

$story = fn (string $title, array $attributes = []): Post => tap(Post::factory()->for($fox, 'author')->make([
    'title' => $title,
    'slug' => str($title)->slug()->toString(),
    'status' => PostStatus::Published,
    'published_at' => now()->subHour(),
    'is_mature' => false,
    ...$attributes,
]))->save();

$story('Deleted story')->delete();
$story('Hidden story', ['status' => PostStatus::Hidden, 'hidden_at' => now()]);
$story('Mature story', ['is_mature' => true]);
$story('Draft story', ['status' => PostStatus::Draft, 'published_at' => null]);

$discussed = $story('Discussed story');
$comment = fn (string $body, ?Comment $parent = null): Comment => Comment::create([
    'post_id' => $discussed->id, 'user_id' => $fox->id, 'parent_id' => $parent?->id, 'body' => $body,
]);
$comment('Visible thread');
$comment('Deleted without replies')->delete();
$answered = $comment('Deleted with a reply');
$comment('Reply that keeps the thread', $answered);
$comment('Deleted reply', $answered)->delete();
$answered->delete();
$comment('Hidden by a moderator')->update(['hidden_at' => now()]);

$text = fn (string $text, array $marks = []): array => ['type' => 'text', 'text' => $text, ...($marks ? ['marks' => $marks] : [])];
$mark = fn (string $type, ?array $attrs = null): array => ['type' => $type, ...($attrs === null ? [] : ['attrs' => $attrs])];
$block = fn (string $type, array $content = [], ?array $attrs = null): array => ['type' => $type, ...($attrs === null ? [] : ['attrs' => $attrs]), ...($content ? ['content' => $content] : [])];
$doc = fn (array ...$content): array => ['type' => 'doc', 'content' => $content];
$link = fn (mixed $href, array $attrs = []): array => $doc($block('paragraph', [$text('click', [$mark('link', ['href' => $href, ...$attrs])])]));

$documents = [
    'empty paragraph' => $doc($block('paragraph')),
    'only whitespace' => $doc($block('paragraph', [$text("  \u{00A0} ")])),
    'script text' => $doc($block('paragraph', [$text('<script>alert("x")</script> \'&amp;\'')])),
    'iframe' => $doc($block('iframe', [], ['src' => 'https://evil.test']), $block('paragraph', [$text('Hi')], ['onclick' => 'x()', 'style' => 'color:red'])),
    'unknown node with children' => $doc($block('details', [$block('paragraph', [$text('inside')])])),
    'unknown mark' => $doc($block('paragraph', [$text('a', [$mark('highlight', ['color' => '"><script>'])])])),
    'marks with attributes' => $doc($block('paragraph', [$text('a', [$mark('bold', ['class' => 'x', 'onclick' => 'y'])])])),
    'code block language' => $doc($block('codeBlock', [$text('let a = "<b>";')], ['language' => '"><script>alert(1)</script>'])),
    'code block drops marks' => $doc($block('codeBlock', [$text('x', [$mark('bold')])])),
    'ordered list start' => $doc($block('orderedList', [$block('listItem', [$block('paragraph', [$text('five')])])], ['start' => 5])),
    'image and mention' => $doc($block('image', [], ['src' => 'x', 'onerror' => 'alert(1)']), $block('mention', [], ['id' => '<b>'])),
    'rule and break' => $doc($block('horizontalRule'), $block('paragraph', [$text('a'), $block('hardBreak'), $text('b')])),
    'overlapping marks' => $doc($block('paragraph', [$text('a', [$mark('bold')]), $text('b', [$mark('bold'), $mark('italic')]), $text('c', [$mark('italic')])])),
    'two adjacent links' => $doc($block('paragraph', [$text('a', [$mark('link', ['href' => 'https://a.test'])]), $text('b', [$mark('link', ['href' => 'https://b.test'])])])),
    'wide characters' => $doc($block('paragraph', [$text(str_repeat('漢字かな', 40))])),
    'emoji' => $doc($block('paragraph', [$text(str_repeat('👍 ok ', 80))])),
    'long text' => $doc($block('paragraph', [$text(str_repeat("don't well-known - word ", 60))])),
    'accents' => $doc($block('paragraph', [$text('Déjà vu — naïve café')])),
];

foreach ([1, 2, 3, 4, 9] as $level) {
    $documents["heading level $level"] = $doc($block('heading', [$text('Title')], ['level' => $level]));
}

$hrefs = [
    'https://example.com', 'http://example.com/?a=1&b="2"', 'mailto:a@b.test', 'tel:+123', '/relative', '#anchor', '?q=1', 'example.com/x', '', ' ',
    'javascript:alert(1)', 'JaVaScRiPt:alert(1)', ' javascript:alert(1)', "java\nscript:alert(1)", "java\tscript:alert(1)", "\u{0001}javascript:alert(1)",
    "\u{00A0}javascript:alert(1)", "\u{2028}javascript:alert(1)", 'javascript&colon;alert(1)', '&#106;avascript:alert(1)', 'data:text/html,<script>alert(1)</script>',
    'vbscript:msgbox(1)', 'file:///etc/passwd', 'blob:https://x', 'x-custom+a.b:go', 'https:javascript:alert(1)', '"onmouseover="alert(1)', "'><script>alert(1)</script>",
    'a1javascript:alert(1)', '//evil.test', 'view-source:x', 'ftp://x', 'java\\0script:alert(1)',
];

foreach ($hrefs as $href) {
    $documents['link '.json_encode($href)] = $link($href);
}

$documents['link with extra attributes'] = $link('https://example.com', ['rel' => 'opener', 'target' => '_self', 'class' => 'phish', 'onclick' => 'x()']);
$documents['link without href'] = $doc($block('paragraph', [$text('a', [$mark('link')])]));
$documents['link with array href'] = $link(['x']);

mt_srand(20261226);
$pick = fn (array $options): mixed => $options[mt_rand(0, count($options) - 1)];
$inline = function () use ($text, $mark, $block, $pick): array {
    return array_map(function () use ($text, $mark, $block, $pick): array {
        if (mt_rand(0, 9) === 0) {
            return $block('hardBreak');
        }

        $marks = array_values(array_filter([$mark('bold'), $mark('italic'), $mark('strike'), $mark('code'), $mark('link', ['href' => $pick(['https://a.test', 'https://b.test/?x=1&y=2', 'javascript:x'])])], fn (): bool => mt_rand(0, 2) === 0));

        return $text($pick(['one', ' two ', "it's", '<i>', 'a & b', '"q"', 'well-known', '-', '👍', 'é']), $marks);
    }, range(1, mt_rand(1, 6)));
};
$node = function (int $depth) use (&$node, $inline, $block, $text, $pick): array {
    $children = fn (): array => array_map(fn (): array => $node($depth + 1), range(1, mt_rand(1, 2)));

    return match ($depth > 2 ? 'paragraph' : $pick(['paragraph', 'paragraph', 'heading', 'blockquote', 'bulletList', 'orderedList', 'codeBlock', 'horizontalRule'])) {
        'heading' => $block('heading', $inline(), ['level' => mt_rand(1, 4)]),
        'blockquote' => $block('blockquote', $children()),
        'bulletList' => $block('bulletList', [$block('listItem', $children()), $block('listItem', $children())]),
        'orderedList' => $block('orderedList', [$block('listItem', $children())], ['start' => mt_rand(1, 3)]),
        'codeBlock' => $block('codeBlock', [$text('if (a < b) { c("d"); }')], ['language' => $pick([null, 'rust'])]),
        'horizontalRule' => $block('horizontalRule'),
        default => $block('paragraph', $inline()),
    };
};

for ($i = 0; $i < 400; $i++) {
    $documents["random $i"] = $doc(...array_map(fn (): array => $node(0), range(1, mt_rand(1, 4))));
}

$render = fn (array $document): array => (array) (new RenderPostBody)->handle($document);
$cases = [];

foreach ($documents as $name => $document) {
    $cases[] = ['name' => $name, 'document' => $document, 'rendered' => $render($document)];
}

file_put_contents(__DIR__.'/rendered-stories.json', json_encode($cases, JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT));

echo count($cases).' documents, '.Post::withTrashed()->count().' posts, '.User::count()." users\n";
echo 'link with null rel and target: '.$render($link('https://example.com', ['rel' => null, 'target' => null]))['html']."\n";
echo 'accented link: '.$render($link('https://example.com/é'))['html']."\n";
