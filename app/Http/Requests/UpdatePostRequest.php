<?php

namespace App\Http\Requests;

use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;

class UpdatePostRequest extends FormRequest
{
    private const int MAX_BODY_BYTES = 512_000;

    /**
     * Determine if the user is authorized to make this request.
     */
    public function authorize(): bool
    {
        return $this->user()->can('update', $this->route('post'));
    }

    /**
     * Get the validation rules that apply to the request.
     *
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        return [
            'title' => ['sometimes', 'nullable', 'string', 'max:200'],
            'body' => [
                'sometimes',
                'nullable',
                'array',
                function (string $attribute, mixed $value, \Closure $fail): void {
                    if (strlen((string) json_encode($value)) > self::MAX_BODY_BYTES) {
                        $fail(__('This story is too long to save.'));
                    }
                },
            ],
            'body.type' => ['required_with:body', 'in:doc'],
            'body.content' => ['sometimes', 'array'],
            'is_mature' => ['sometimes', 'boolean'],
        ];
    }

    /**
     * Get the validated post attributes in the shape the UpdatePost action expects.
     *
     * @return array{title?: string|null, body?: array<string, mixed>|null, is_mature?: bool}
     */
    public function postAttributes(): array
    {
        return $this->safe()->only(['title', 'body', 'is_mature']);
    }
}
