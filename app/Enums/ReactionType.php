<?php

namespace App\Enums;

enum ReactionType: string
{
    case Love = 'love';
    case Funny = 'funny';
    case Wow = 'wow';
    case Sad = 'sad';
    case Angry = 'angry';
    case Grateful = 'grateful';

    /**
     * Get the emoji shown for the reaction.
     */
    public function emoji(): string
    {
        return match ($this) {
            self::Love => '❤️',
            self::Funny => '😂',
            self::Wow => '😮',
            self::Sad => '😢',
            self::Angry => '😡',
            self::Grateful => '🙏',
        };
    }

    /**
     * Get the human readable label for the reaction.
     */
    public function label(): string
    {
        return match ($this) {
            self::Love => 'Love',
            self::Funny => 'Funny',
            self::Wow => 'Wow',
            self::Sad => 'Sad',
            self::Angry => 'Angry',
            self::Grateful => 'Grateful',
        };
    }
}
