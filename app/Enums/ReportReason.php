<?php

namespace App\Enums;

enum ReportReason: string
{
    case Illegal = 'illegal';
    case UnlabelledMature = 'unlabelled_mature';
    case Harassment = 'harassment';
    case Spam = 'spam';
    case Other = 'other';

    /**
     * Get the human readable label for the reason.
     */
    public function label(): string
    {
        return match ($this) {
            self::Illegal => 'Illegal content',
            self::UnlabelledMature => 'Mature content not labelled',
            self::Harassment => 'Harassment or doxxing',
            self::Spam => 'Spam',
            self::Other => 'Something else',
        };
    }
}
