<!DOCTYPE html>
<html lang="{{ str_replace('_', '-', app()->getLocale()) }}"  @class(['dark' => ($appearance ?? 'system') == 'dark'])>
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">

        {{-- Inline script to detect system dark mode preference and apply it immediately --}}
        <script>
            (function() {
                const appearance = '{{ $appearance ?? "system" }}';

                if (appearance === 'system') {
                    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;

                    if (prefersDark) {
                        document.documentElement.classList.add('dark');
                    }
                }
            })();
        </script>

        {{-- Inline style to set the HTML background color based on our theme in app.css --}}
        <style>
            html {
                background-color: oklch(1 0 0);
            }

            html.dark {
                background-color: oklch(0.145 0 0);
            }
        </style>

        <link rel="icon" href="/favicon.ico" sizes="any">
        <link rel="icon" href="/favicon.svg" type="image/svg+xml">
        <link rel="apple-touch-icon" href="/apple-touch-icon.png">
        <link rel="manifest" href="/site.webmanifest">
        <meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)">
        <meta name="theme-color" content="#0a0a0a" media="(prefers-color-scheme: dark)">

        {{-- Home-screen app on iOS: title, status bar and a launch screen per iPhone size --}}
        <meta name="apple-mobile-web-app-capable" content="yes">
        <meta name="mobile-web-app-capable" content="yes">
        <meta name="apple-mobile-web-app-title" content="Honest Thoughts">
        <meta name="apple-mobile-web-app-status-bar-style" content="default">
        @foreach ([
            [1320, 2868, 440, 956, 3],
            [1206, 2622, 402, 874, 3],
            [1290, 2796, 430, 932, 3],
            [1179, 2556, 393, 852, 3],
            [1284, 2778, 428, 926, 3],
            [1170, 2532, 390, 844, 3],
            [1125, 2436, 375, 812, 3],
            [1242, 2688, 414, 896, 3],
            [828, 1792, 414, 896, 2],
            [750, 1334, 375, 667, 2],
        ] as [$imageWidth, $imageHeight, $deviceWidth, $deviceHeight, $pixelRatio])
            <link rel="apple-touch-startup-image" href="/splash/apple-splash-{{ $imageWidth }}x{{ $imageHeight }}.png" media="(device-width: {{ $deviceWidth }}px) and (device-height: {{ $deviceHeight }}px) and (-webkit-device-pixel-ratio: {{ $pixelRatio }}) and (orientation: portrait)">
        @endforeach

        {{--
            Description and link previews: crawlers don't run JavaScript, so these are rendered here on the server.
            Pages can pass their own 'openGraph' view data (stories, author profiles); every other page uses the site's.
        --}}
        @php
            $openGraph = array_merge([
                'type' => 'website',
                'title' => config('app.name'),
                'url' => url()->current(),
                'image' => route('share-image'),
            ], array_filter($openGraph ?? []));
            $openGraph['description'] ??= config('app.description');
        @endphp
        <meta name="description" content="{{ $openGraph['description'] }}">
        <link rel="canonical" href="{{ $openGraph['url'] }}">
        <meta property="og:type" content="{{ $openGraph['type'] }}">
        <meta property="og:site_name" content="{{ config('app.name') }}">
        <meta property="og:title" content="{{ $openGraph['title'] }}">
        <meta property="og:description" content="{{ $openGraph['description'] }}">
        <meta property="og:url" content="{{ $openGraph['url'] }}">
        <meta property="og:image" content="{{ $openGraph['image'] }}">
        <meta property="og:image:width" content="{{ \App\Actions\Posts\RenderShareImage::WIDTH }}">
        <meta property="og:image:height" content="{{ \App\Actions\Posts\RenderShareImage::HEIGHT }}">
        <meta name="twitter:card" content="summary_large_image">
        <meta name="twitter:title" content="{{ $openGraph['title'] }}">
        <meta name="twitter:description" content="{{ $openGraph['description'] }}">
        <meta name="twitter:image" content="{{ $openGraph['image'] }}">

        @fonts

        @vite(['resources/css/app.css', 'resources/js/app.ts', "resources/js/pages/{$page['component']}.vue"])
        <x-inertia::head>
            <title>{{ config('app.name', 'Laravel') }}</title>
        </x-inertia::head>
    </head>
    <body class="font-sans antialiased">
        <x-inertia::app />
    </body>
</html>
