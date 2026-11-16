<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    /**
     * Run the migrations.
     *
     * A reader may report a post and, separately, comments on it, so uniqueness
     * of reports is enforced per post or per comment in the application.
     */
    public function up(): void
    {
        Schema::table('reports', function (Blueprint $table) {
            $table->dropUnique(['post_id', 'reporter_id']);
            $table->foreignId('comment_id')->nullable()->after('post_id')->constrained()->cascadeOnDelete();
            $table->index(['post_id', 'reporter_id']);
        });
    }

    /**
     * Reverse the migrations.
     */
    public function down(): void
    {
        Schema::table('reports', function (Blueprint $table) {
            $table->dropIndex(['post_id', 'reporter_id']);
            $table->dropConstrainedForeignId('comment_id');
            $table->unique(['post_id', 'reporter_id']);
        });
    }
};
