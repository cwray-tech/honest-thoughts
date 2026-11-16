<?php

namespace App\Http\Requests;

use App\Models\Comment;
use App\Models\Post;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Foundation\Http\FormRequest;
use Illuminate\Validation\Rule;

class StoreCommentRequest extends FormRequest
{
    /**
     * Determine if the user is authorized to make this request.
     */
    public function authorize(): bool
    {
        return $this->user()->can('comment', $this->route('post'));
    }

    /**
     * Get the validation rules that apply to the request.
     *
     * @return array<string, ValidationRule|array<mixed>|string>
     */
    public function rules(): array
    {
        /** @var Post $post */
        $post = $this->route('post');

        return [
            'body' => ['required', 'string', 'max:2000'],
            'reply_to' => [
                'nullable',
                'integer',
                Rule::exists('comments', 'id')
                    ->where('post_id', $post->id)
                    ->whereNull('deleted_at')
                    ->whereNull('hidden_at'),
            ],
        ];
    }

    /**
     * Get custom messages for validator errors.
     *
     * @return array<string, string>
     */
    public function messages(): array
    {
        return [
            'body.required' => __('Write something before posting.'),
            'reply_to.exists' => __('That comment is no longer available.'),
        ];
    }

    /**
     * Get the comment being replied to, if any.
     */
    public function replyTo(): ?Comment
    {
        if (! $this->filled('reply_to')) {
            return null;
        }

        return Comment::query()->whereKey($this->integer('reply_to'))->first();
    }
}
