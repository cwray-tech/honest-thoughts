<?php

namespace App\Http\Controllers;

use App\Actions\Users\ConfirmMatureContent;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\Response;

class MatureContentController extends Controller
{
    /**
     * Ask the reader to confirm they are an adult and want to see mature stories.
     */
    public function show(Request $request): Response
    {
        return Inertia::render('MatureContent', [
            'returnTo' => $this->safeReturnPath($request->query('return_to')),
            'confirmed' => $request->user()->canViewMatureContent(),
        ]);
    }

    /**
     * Record the reader's confirmation.
     */
    public function store(Request $request, ConfirmMatureContent $confirmMatureContent): RedirectResponse
    {
        $request->validate([
            'confirm' => ['accepted'],
            'return_to' => ['nullable', 'string', 'max:2000'],
        ]);

        $confirmMatureContent->handle($request->user());

        return redirect($this->safeReturnPath($request->input('return_to')) ?? route('home'));
    }

    /**
     * Only allow redirecting back to a path on this site.
     */
    private function safeReturnPath(mixed $path): ?string
    {
        if (! is_string($path) || ! str_starts_with($path, '/') || str_starts_with($path, '//') || str_contains($path, '\\')) {
            return null;
        }

        return $path;
    }
}
