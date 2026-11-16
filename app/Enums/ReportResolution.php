<?php

namespace App\Enums;

enum ReportResolution: string
{
    case Dismiss = 'dismiss';
    case HidePost = 'hide_post';
    case MarkMature = 'mark_mature';
    case RemoveComment = 'remove_comment';
}
