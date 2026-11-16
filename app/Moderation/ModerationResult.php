<?php

namespace App\Moderation;

final readonly class ModerationResult
{
    public function __construct(
        public bool $isMature = false,
        public bool $requiresReview = false,
        public ?string $reason = null,
    ) {}

    /**
     * The post may be published as the author labelled it.
     */
    public static function approved(): self
    {
        return new self;
    }

    /**
     * The post may be published but must be labelled as mature.
     */
    public static function mature(?string $reason = null): self
    {
        return new self(isMature: true, reason: $reason);
    }

    /**
     * The post must be hidden until a moderator reviews it.
     */
    public static function holdForReview(string $reason): self
    {
        return new self(requiresReview: true, reason: $reason);
    }
}
