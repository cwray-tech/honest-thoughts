use std::ops::RangeInclusive;

use serde_json::Value;

use crate::actions::stories;
use crate::models::Post;

/// The length pages aim for: about six minutes of reading.
const TARGET_WORDS: usize = 1_500;

/// A heading this close to the target starts the next page, even if another break is closer.
const HEADING_WORDS: RangeInclusive<usize> = 1_000..=1_900;

/// No page is shorter than this, so a story never ends on a page with a few lines.
const MIN_WORDS: usize = 400;

/// A story split into the pages that readers turn. Only the top-level blocks of its document are
/// divided, never the inside of one.
pub struct StoryPages<'a> {
    post: &'a Post,
    starts: Vec<usize>,
}

impl<'a> StoryPages<'a> {
    pub fn of(post: &'a Post) -> Self {
        Self {
            post,
            starts: page_starts(stories::blocks(post.body.as_ref())),
        }
    }

    pub fn count(&self) -> usize {
        self.starts.len()
    }

    pub fn has(&self, number: usize) -> bool {
        (1..=self.count()).contains(&number)
    }

    /// The page itself, or the last one if the story has become shorter.
    pub fn nearest_to(&self, number: usize) -> usize {
        number.clamp(1, self.count())
    }

    pub fn html(&self, number: usize) -> Option<String> {
        if self.count() == 1 {
            return self.post.body_html.clone();
        }

        Some(stories::render_blocks(self.blocks(number)))
    }

    pub fn excerpt(&self, number: usize) -> Option<String> {
        if number == 1 {
            return self.post.excerpt.clone();
        }

        stories::excerpt_of(self.blocks(number))
    }

    fn blocks(&self, number: usize) -> &'a [Value] {
        let blocks = stories::blocks(self.post.body.as_ref());
        let end = self.starts.get(number).copied().unwrap_or(blocks.len());

        &blocks[self.starts[number - 1]..end]
    }
}

/// The index of each page's first block. The first page always starts at the first block.
pub fn page_starts(blocks: &[Value]) -> Vec<usize> {
    let mut words_before = vec![0];
    for block in blocks {
        words_before.push(words_before[words_before.len() - 1] + stories::reading_length(block));
    }

    let mut starts = vec![0];
    while let Some(start) = next_start(blocks, &words_before, starts[starts.len() - 1]) {
        starts.push(start);
    }

    starts
}

fn next_start(blocks: &[Value], words_before: &[usize], start: usize) -> Option<usize> {
    let words_left = words_before[blocks.len()] - words_before[start];

    if words_left < TARGET_WORDS + MIN_WORDS {
        return None;
    }

    let page_words = |end: usize| words_before[end] - words_before[start];
    // Going backwards, so that dividers and blank lines stay at the end of the page they follow...
    let breaks = (start + 1..blocks.len()).rev().filter(|&end| {
        page_words(end) >= MIN_WORDS && words_left - page_words(end) >= MIN_WORDS && !is_heading(&blocks[end - 1])
    });
    let distance = |end: &usize| page_words(*end).abs_diff(TARGET_WORDS);

    breaks
        .clone()
        .filter(|&end| is_heading(&blocks[end]) && HEADING_WORDS.contains(&page_words(end)))
        .min_by_key(distance)
        .or_else(|| breaks.min_by_key(distance))
}

fn is_heading(block: &Value) -> bool {
    block["type"] == "heading"
}
