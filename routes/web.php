<?php

use App\Http\Controllers\AuthorController;
use App\Http\Controllers\CommentController;
use App\Http\Controllers\CommentReportController;
use App\Http\Controllers\FeedController;
use App\Http\Controllers\MatureContentController;
use App\Http\Controllers\PostController;
use App\Http\Controllers\ReactionController;
use App\Http\Controllers\ReportController;
use Illuminate\Support\Facades\Route;

Route::get('/', FeedController::class)->name('home');

Route::middleware(['auth'])->group(function () {
    Route::get('mature-content', [MatureContentController::class, 'show'])->name('mature-content.show');
    Route::post('mature-content', [MatureContentController::class, 'store'])->name('mature-content.store');
});

Route::middleware(['auth', 'verified'])->group(function () {
    Route::post('posts/{post}/reports', [ReportController::class, 'store'])
        ->middleware('throttle:10,1')
        ->name('posts.reports.store');

    Route::put('posts/{post}/reaction', [ReactionController::class, 'update'])
        ->middleware('throttle:60,1')
        ->name('posts.reaction.update');

    Route::post('posts/{post}/comments', [CommentController::class, 'store'])
        ->middleware('throttle:10,1')
        ->name('posts.comments.store');
    Route::delete('comments/{comment}', [CommentController::class, 'destroy'])->name('comments.destroy');
    Route::post('comments/{comment}/reports', [CommentReportController::class, 'store'])
        ->middleware('throttle:10,1')
        ->name('comments.reports.store');
});

require __DIR__.'/write.php';
require __DIR__.'/admin.php';
require __DIR__.'/settings.php';

Route::get('@{user:username}', [AuthorController::class, 'show'])->name('authors.show');
Route::get('@{user:username}/{post:slug}', [PostController::class, 'show'])
    ->scopeBindings()
    ->name('posts.show');
