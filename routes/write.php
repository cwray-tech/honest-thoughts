<?php

use App\Http\Controllers\Write\PublishStoryController;
use App\Http\Controllers\Write\StoryController;
use Illuminate\Support\Facades\Route;

Route::middleware(['auth', 'verified'])->group(function () {
    Route::get('write', [StoryController::class, 'index'])->name('dashboard');
    Route::post('write', [StoryController::class, 'store'])->name('write.store');
    Route::get('write/{post}/edit', [StoryController::class, 'edit'])->name('write.edit');
    Route::patch('write/{post}', [StoryController::class, 'update'])
        ->middleware('throttle:120,1')
        ->name('write.update');
    Route::delete('write/{post}', [StoryController::class, 'destroy'])->name('write.destroy');

    Route::post('write/{post}/publish', [PublishStoryController::class, 'store'])->name('write.publish');
    Route::delete('write/{post}/publish', [PublishStoryController::class, 'destroy'])->name('write.unpublish');
});
