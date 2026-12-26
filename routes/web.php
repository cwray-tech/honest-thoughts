<?php

use App\Http\Controllers\AuthorController;
use App\Http\Controllers\CommentController;
use App\Http\Controllers\CommentReportController;
use App\Http\Controllers\FeedController;
use App\Http\Controllers\FollowController;
use App\Http\Controllers\FollowingController;
use App\Http\Controllers\FollowNotificationController;
use App\Http\Controllers\MatureContentController;
use App\Http\Controllers\NotificationController;
use App\Http\Controllers\PostController;
use App\Http\Controllers\ReactionController;
use App\Http\Controllers\ReportController;
use App\Http\Controllers\ShareImageController;
use App\Http\Controllers\SiteShareImageController;
use Illuminate\Support\Facades\Route;

Route::get('/', FeedController::class)->name('home');
Route::get('share-image.png', SiteShareImageController::class)->name('share-image');

Route::middleware(['auth'])->group(function () {
    Route::get('mature-content', [MatureContentController::class, 'show'])->name('mature-content.show');
    Route::post('mature-content', [MatureContentController::class, 'store'])->name('mature-content.store');
});

Route::middleware(['auth'])->group(function () {
    Route::post('posts/{post}/reports', [ReportController::class, 'store'])
        ->middleware('throttle:10,1,reports')
        ->name('posts.reports.store');

    Route::put('posts/{post}/reaction', [ReactionController::class, 'update'])
        ->middleware('throttle:60,1,reactions')
        ->name('posts.reaction.update');

    Route::post('posts/{post}/comments', [CommentController::class, 'store'])
        ->middleware('throttle:10,1,comments')
        ->name('posts.comments.store');
    Route::delete('comments/{comment}', [CommentController::class, 'destroy'])->name('comments.destroy');
    Route::post('comments/{comment}/reports', [CommentReportController::class, 'store'])
        ->middleware('throttle:10,1,reports')
        ->name('comments.reports.store');

    Route::get('following', FollowingController::class)->name('following');
    Route::post('@{user:username}/follow', [FollowController::class, 'store'])
        ->middleware('throttle:30,1,follows')
        ->name('authors.follow.store');
    Route::delete('@{user:username}/follow', [FollowController::class, 'destroy'])->name('authors.follow.destroy');
    Route::put('@{user:username}/follow/notifications', [FollowNotificationController::class, 'update'])
        ->middleware('throttle:30,1,follows')
        ->name('authors.follow.notifications.update');

    Route::get('notifications', [NotificationController::class, 'index'])->name('notifications.index');
    Route::post('notifications/read-all', [NotificationController::class, 'readAll'])->name('notifications.read-all');
    Route::post('notifications/{notification}/read', [NotificationController::class, 'read'])
        ->whereUuid('notification')
        ->name('notifications.read');
});

require __DIR__.'/write.php';
require __DIR__.'/admin.php';
require __DIR__.'/settings.php';

Route::get('@{user:username}', [AuthorController::class, 'show'])->name('authors.show');
Route::get('@{user:username}/{post:slug}/share-image.png', ShareImageController::class)
    ->scopeBindings()
    ->name('posts.share-image');
Route::get('@{user:username}/{post:slug}', [PostController::class, 'show'])
    ->scopeBindings()
    ->name('posts.show');
