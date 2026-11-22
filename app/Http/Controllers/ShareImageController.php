<?php

namespace App\Http\Controllers;

use App\Actions\Posts\RenderShareImage;
use App\Models\Post;
use App\Models\User;
use Illuminate\Http\Response;
use Illuminate\Support\Facades\Cache;

class ShareImageController extends Controller
{
    /**
     * Serve a story's Open Graph image, rendering it once per headline.
     *
     * Only stories anyone may read get an image, so mature or unpublished stories never leak their text.
     */
    public function __invoke(User $user, Post $post, RenderShareImage $renderShareImage): Response
    {
        if (! $post->isReadableBy(null)) {
            abort(404);
        }

        $cacheKey = sprintf(
            'share-image:%d:%s',
            $post->id,
            md5(RenderShareImage::VERSION.'|'.$renderShareImage->siteAddress().'|'.$renderShareImage->headline($post)),
        );

        $png = base64_decode(Cache::remember(
            $cacheKey,
            now()->addDays(30),
            fn (): string => base64_encode($renderShareImage->handle($post)),
        ));

        return response($png, 200, [
            'Content-Type' => 'image/png',
            'Cache-Control' => 'public, max-age=86400',
        ]);
    }
}
