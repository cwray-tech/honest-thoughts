<?php

namespace App\Http\Controllers;

use App\Actions\Posts\RenderShareImage;
use Illuminate\Http\Response;
use Illuminate\Support\Facades\Cache;

class SiteShareImageController extends Controller
{
    /**
     * The line the site's own link preview leads with.
     */
    public const string HEADLINE = 'Say what you really think.';

    /**
     * Serve the Open Graph image used for pages that have none of their own, like the home page.
     */
    public function __invoke(RenderShareImage $renderShareImage): Response
    {
        $cacheKey = sprintf(
            'share-image:site:%s',
            md5(RenderShareImage::VERSION.'|'.$renderShareImage->siteAddress().'|'.self::HEADLINE),
        );

        $png = base64_decode(Cache::remember(
            $cacheKey,
            now()->addDays(30),
            fn (): string => base64_encode($renderShareImage->forHeadline(self::HEADLINE)),
        ));

        return response($png, 200, [
            'Content-Type' => 'image/png',
            'Cache-Control' => 'public, max-age=86400',
        ]);
    }
}
