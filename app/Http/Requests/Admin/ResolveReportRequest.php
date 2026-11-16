<?php

namespace App\Http\Requests\Admin;

use App\Enums\ReportResolution;
use App\Models\Report;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Validator;

class ResolveReportRequest extends FormRequest
{
    /**
     * Get the validation rules that apply to the request.
     *
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'resolution' => ['required', Rule::enum(ReportResolution::class)],
        ];
    }

    /**
     * Get the "after" validation callables for the request.
     *
     * @return array<int, \Closure(Validator): void>
     */
    public function after(): array
    {
        return [
            function (Validator $validator): void {
                /** @var Report $report */
                $report = $this->route('report');

                if ($this->input('resolution') === ReportResolution::RemoveComment->value && $report->comment_id === null) {
                    $validator->errors()->add('resolution', __('Only reports about a comment can remove a comment.'));
                }
            },
        ];
    }
}
