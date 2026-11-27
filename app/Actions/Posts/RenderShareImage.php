<?php

namespace App\Actions\Posts;

use App\Models\Post;
use Illuminate\Support\Str;
use Intervention\Image\Drivers\Gd\Driver;
use Intervention\Image\Geometry\Point;
use Intervention\Image\ImageManager;
use Intervention\Image\Interfaces\FontInterface;
use Intervention\Image\Interfaces\ImageInterface;
use Intervention\Image\Typography\FontFactory;

/**
 * Render the 1200×630 Open Graph image shown when a story is shared.
 *
 * The story's share quote (or its title when it has none) is set large on a white
 * card, with the site logo and address in the lower right corner.
 */
class RenderShareImage
{
    public const int WIDTH = 1200;

    public const int HEIGHT = 630;

    /**
     * Bump to regenerate every cached image after changing the design.
     */
    public const int VERSION = 1;

    private const int PADDING = 80;

    private const int FOOTER_HEIGHT = 64;

    private const int TEXT_BOTTOM_GAP = 48;

    /**
     * Font sizes to try for the headline, largest first, until the text fits.
     *
     * @var list<int>
     */
    private const array HEADLINE_SIZES = [76, 68, 60, 54, 48, 42];

    private const string INK = '#171717';

    private const string MUTED_INK = '#525252';

    /**
     * Render the share image for a post as PNG bytes.
     */
    public function handle(Post $post): string
    {
        return $this->forHeadline($this->headline($post));
    }

    /**
     * Render a share image leading with any headline, e.g. the site's own pitch.
     */
    public function forHeadline(string $headline): string
    {
        return $this->render($headline, $this->siteAddress())
            ->encodeUsingMediaType('image/png')
            ->toString();
    }

    /**
     * The text the image leads with: the share quote in curly quotes, or the title.
     */
    public function headline(Post $post): string
    {
        $quote = Str::squish((string) $post->share_quote);

        if ($quote !== '') {
            return '“'.trim($quote, '"“”').'”';
        }

        return Str::squish($post->title);
    }

    /**
     * The site's address without its scheme, e.g. "honestthoughts.com".
     */
    public function siteAddress(): string
    {
        $url = (string) config('app.url');
        $host = parse_url($url, PHP_URL_HOST) ?: $url;

        return Str::after($host, 'www.');
    }

    private function render(string $headline, string $siteAddress): ImageInterface
    {
        $image = ImageManager::usingDriver(Driver::class)
            ->createImage(self::WIDTH, self::HEIGHT)
            ->fill('#ffffff');

        $this->drawHeadline($image, $headline);
        $this->drawFooter($image, $siteAddress);

        return $image;
    }

    private function drawHeadline(ImageInterface $image, string $headline): void
    {
        $maxWidth = self::WIDTH - (self::PADDING * 2);
        $maxHeight = self::HEIGHT - (self::PADDING * 2) - self::FOOTER_HEIGHT - self::TEXT_BOTTOM_GAP;

        foreach (self::HEADLINE_SIZES as $size) {
            $font = $this->headlineFont($size, $maxWidth);

            if ($this->textHeight($image, $headline, $font) <= $maxHeight) {
                break;
            }
        }

        $headline = $this->truncateToFit($image, $headline, $font, $maxHeight);
        $top = self::PADDING + intdiv($maxHeight - $this->textHeight($image, $headline, $font), 2);

        $image->text($headline, self::PADDING, max(self::PADDING, $top), $font);
    }

    private function drawFooter(ImageInterface $image, string $siteAddress): void
    {
        $logoSize = self::FOOTER_HEIGHT;
        $logoLeft = self::WIDTH - self::PADDING - $logoSize;
        $footerTop = self::HEIGHT - self::PADDING - $logoSize;

        $logo = ImageManager::usingDriver(Driver::class)
            ->decodePath(resource_path('images/og-logo.png'))
            ->scale($logoSize, $logoSize);

        $image->insert($logo, $logoLeft, $footerTop);

        $image->text($siteAddress, $logoLeft - 20, $footerTop + intdiv($logoSize, 2), FontFactory::build(function (FontFactory $font): void {
            $font->filename(resource_path('fonts/og/Inter-Medium.ttf'));
            $font->size(30);
            $font->color(self::MUTED_INK);
            $font->align(horizontal: 'right', vertical: 'center');
        }));
    }

    private function headlineFont(int $size, int $wrapWidth): FontInterface
    {
        return FontFactory::build(function (FontFactory $font) use ($size, $wrapWidth): void {
            $font->filename(resource_path('fonts/og/RobotoSlab-Bold.ttf'));
            $font->size($size);
            $font->color(self::INK);
            $font->lineHeight(1.45);
            $font->align(horizontal: 'left', vertical: 'top');
            $font->wrap($wrapWidth);
        });
    }

    /**
     * Drop words from the end, adding an ellipsis, until even the smallest size fits.
     */
    private function truncateToFit(ImageInterface $image, string $text, FontInterface $font, int $maxHeight): string
    {
        $words = explode(' ', $text);

        while (count($words) > 1 && $this->textHeight($image, $text, $font) > $maxHeight) {
            array_pop($words);
            $text = rtrim(implode(' ', $words), ' ,.;:—-').'…';
        }

        return $text;
    }

    private function textHeight(ImageInterface $image, string $text, FontInterface $font): int
    {
        $fonts = $image->driver()->fontProcessor();
        $lines = $fonts->textBlock($text, $font, new Point)->count();

        return $fonts->leading($font) * ($lines - 1) + $fonts->capHeight($font);
    }
}
