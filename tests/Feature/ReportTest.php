<?php

use App\Enums\PostStatus;
use App\Enums\ReportStatus;
use App\Models\Post;
use App\Models\Report;
use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;

describe('reporting a story', function () {
    test('stores the report for moderators', function () {
        $post = Post::factory()->published()->create();
        $reader = User::factory()->create();

        $this->actingAs($reader)
            ->post(route('posts.reports.store', $post), ['reason' => 'illegal', 'details' => 'Doxxes someone.'])
            ->assertSessionHasNoErrors();

        expect(Report::sole())
            ->post_id->toBe($post->id)
            ->reporter_id->toBe($reader->id)
            ->details->toBe('Doxxes someone.')
            ->status->toBe(ReportStatus::Open);
    });

    test('rejects a second report of the same story by the same reader', function () {
        $report = Report::factory()->create();

        $this->actingAs($report->reporter)
            ->post(route('posts.reports.store', $report->post), ['reason' => 'spam'])
            ->assertSessionHasErrors(['reason' => 'You have already reported this story.']);

        expect(Report::count())->toBe(1);
    });

    test('rejects an unknown reason', function () {
        $post = Post::factory()->published()->create();

        $this->actingAs(User::factory()->create())
            ->post(route('posts.reports.store', $post), ['reason' => 'boring'])
            ->assertSessionHasErrors('reason');
    });

    test('forbids authors from reporting their own story', function () {
        $post = Post::factory()->published()->create();

        $this->actingAs($post->author)
            ->post(route('posts.reports.store', $post), ['reason' => 'spam'])
            ->assertForbidden();
    });

    test('redirects guests to login', function () {
        $post = Post::factory()->published()->create();

        $this->post(route('posts.reports.store', $post), ['reason' => 'spam'])
            ->assertRedirect(route('login'));
    });
});

describe('moderation queue', function () {
    test('is forbidden to readers who are not admins', function () {
        $report = Report::factory()->create();

        $this->actingAs(User::factory()->create())->get(route('admin.reports.index'))->assertForbidden();
        $this->actingAs(User::factory()->create())
            ->patch(route('admin.reports.update', $report), ['resolution' => 'hide_post'])
            ->assertForbidden();

        expect($report->post->refresh()->status)->toBe(PostStatus::Published);
    });

    test('lists open reports', function () {
        $open = Report::factory()->create();
        Report::factory()->create(['status' => ReportStatus::Dismissed]);

        $this->actingAs(User::factory()->admin()->create())
            ->get(route('admin.reports.index'))
            ->assertInertia(fn (Assert $page) => $page
                ->component('admin/Reports')
                ->has('reports.data', 1)
                ->where('reports.data.0.id', $open->id));
    });

    test('hiding a story closes every open report against it', function () {
        $post = Post::factory()->published()->create();
        [$first, $second] = Report::factory(2)->for($post)->create();
        $admin = User::factory()->admin()->create();

        $this->actingAs($admin)
            ->patch(route('admin.reports.update', $first), ['resolution' => 'hide_post'])
            ->assertRedirect();

        expect($post->refresh()->status)->toBe(PostStatus::Hidden)
            ->and($first->refresh()->status)->toBe(ReportStatus::Actioned)
            ->and($second->refresh()->status)->toBe(ReportStatus::Actioned)
            ->and($first->resolved_by)->toBe($admin->id);
    });

    test('marking a story mature keeps it published', function () {
        $report = Report::factory()->create();

        $this->actingAs(User::factory()->admin()->create())
            ->patch(route('admin.reports.update', $report), ['resolution' => 'mark_mature']);

        expect($report->post->refresh())
            ->status->toBe(PostStatus::Published)
            ->is_mature->toBeTrue();
    });

    test('dismissing a report leaves the story and other reports alone', function () {
        $post = Post::factory()->published()->create();
        [$dismissed, $other] = Report::factory(2)->for($post)->create();

        $this->actingAs(User::factory()->admin()->create())
            ->patch(route('admin.reports.update', $dismissed), ['resolution' => 'dismiss']);

        expect($dismissed->refresh()->status)->toBe(ReportStatus::Dismissed)
            ->and($other->refresh()->status)->toBe(ReportStatus::Open)
            ->and($post->refresh()->status)->toBe(PostStatus::Published);
    });
});
