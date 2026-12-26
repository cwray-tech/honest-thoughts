use std::sync::LazyLock;

use regex::bytes::Regex;
use serde_json::Value;

const WORDS_PER_MINUTE: usize = 230;
const EXCERPT_WIDTH: usize = 220;
const LINK_ATTRIBUTES: &str = r#" target="_blank" rel="nofollow noopener noreferrer ugc""#;

#[derive(Clone, Debug, PartialEq)]
pub struct RenderedStory {
    pub html: String,
    pub excerpt: Option<String>,
    pub reading_time_minutes: u16,
    pub word_count: usize,
}

/// Renders a Tiptap document to HTML.
///
/// Only the nodes and marks matched below produce tags, and only the attributes written here are
/// output, so everything else a client submits is dropped. Text and attribute values are escaped.
pub fn render(document: Option<&Value>) -> RenderedStory {
    let nodes = blocks(document);

    if nodes.is_empty() {
        return RenderedStory {
            html: String::new(),
            excerpt: None,
            reading_time_minutes: 1,
            word_count: 0,
        };
    }

    let text = plain_text(nodes);
    let text = trim(&text);
    let word_count = count_words(text);
    let minutes = word_count.div_ceil(WORDS_PER_MINUTE).max(1);

    RenderedStory {
        html: render_blocks(nodes),
        excerpt: (!text.is_empty()).then(|| excerpt(text)),
        reading_time_minutes: u16::try_from(minutes).unwrap_or(u16::MAX),
        word_count,
    }
}

/// The document's top-level blocks: paragraphs, headings, lists, quotes and so on.
pub fn blocks(document: Option<&Value>) -> &[Value] {
    document.map(children).unwrap_or_default()
}

pub fn render_blocks(blocks: &[Value]) -> String {
    render_nodes(blocks, true)
}

pub fn excerpt_of(blocks: &[Value]) -> Option<String> {
    let text = plain_text(blocks);
    let text = trim(&text);

    (!text.is_empty()).then(|| excerpt(text))
}

/// The block's length in words of any language. Chinese and Japanese don't put spaces between
/// words, so two of their characters count as one word.
pub fn reading_length(block: &Value) -> usize {
    let text = plain_text(std::slice::from_ref(block));

    text.split_whitespace()
        .map(|word| {
            let wide_characters = word.chars().filter(|c| display_width(*c) == 2).count();

            wide_characters.div_ceil(2).max(1)
        })
        .sum()
}

fn children(node: &Value) -> &[Value] {
    node["content"].as_array().map(Vec::as_slice).unwrap_or_default()
}

fn render_nodes(nodes: &[Value], renders_marks: bool) -> String {
    let mut html = String::new();
    let mut open: Vec<Mark> = Vec::new();

    for node in nodes {
        let marks = if renders_marks { marks_of(node) } else { Vec::new() };

        // Close down to the first open mark this node doesn't share, then reopen the ones it does...
        let kept = open.iter().take_while(|mark| marks.contains(mark)).count();
        let closed: Vec<Mark> = open.drain(kept..).collect();
        for mark in closed.iter().rev() {
            html.push_str(mark.closing_tag());
        }
        let reopened = closed
            .into_iter()
            .filter(|mark| marks.contains(mark))
            .collect::<Vec<_>>();
        for mark in reopened.into_iter().chain(marks.iter().cloned()) {
            if !open.contains(&mark) {
                html.push_str(&mark.opening_tag());
                open.push(mark);
            }
        }

        html.push_str(&render_node(node, renders_marks));
    }

    for mark in open.iter().rev() {
        html.push_str(mark.closing_tag());
    }

    html
}

fn render_node(node: &Value, renders_marks: bool) -> String {
    let attributes = &node["attrs"];
    let content = || match children(node) {
        [] => node["text"].as_str().map(escape_html).unwrap_or_default(),
        nodes => render_nodes(nodes, renders_marks),
    };

    match node["type"].as_str() {
        Some("paragraph") => format!("<p>{}</p>", content()),
        Some("blockquote") => format!("<blockquote>{}</blockquote>", content()),
        Some("bulletList") => format!("<ul>{}</ul>", content()),
        Some("listItem") => format!("<li>{}</li>", content()),
        Some("orderedList") => {
            let start = attributes["start"].as_u64().filter(|start| *start > 0);
            let start = start.map(|start| format!(r#" start="{start}""#)).unwrap_or_default();

            format!("<ol{start}>{}</ol>", content())
        }
        Some("heading") => {
            let level = if attributes["level"] == 3 { 3 } else { 2 };

            format!("<h{level}>{}</h{level}>", content())
        }
        Some("codeBlock") => {
            let language = attributes["language"].as_str().filter(|language| !language.is_empty());
            let class = language
                .map(|language| format!(r#" class="language-{}""#, escape_html(language)))
                .unwrap_or_default();

            format!("<pre><code{class}>{}</code></pre>", render_plain(node))
        }
        Some("hardBreak") => "<br>".to_owned(),
        Some("horizontalRule") => "<hr>".to_owned(),
        _ => content(),
    }
}

fn render_plain(node: &Value) -> String {
    render_nodes(children(node), false)
}

#[derive(Clone, Debug, PartialEq)]
enum Mark {
    Bold,
    Italic,
    Strike,
    Code,
    Link(Option<String>),
}

impl Mark {
    fn parse(mark: &Value) -> Option<Self> {
        match mark["type"].as_str()? {
            "bold" => Some(Self::Bold),
            "italic" => Some(Self::Italic),
            "strike" => Some(Self::Strike),
            "code" => Some(Self::Code),
            "link" => {
                let href = mark["attrs"]["href"].as_str().filter(|href| is_allowed_link(href));

                Some(Self::Link(href.map(str::to_owned)))
            }
            _ => None,
        }
    }

    fn opening_tag(&self) -> String {
        match self {
            Self::Bold => "<strong>".to_owned(),
            Self::Italic => "<em>".to_owned(),
            Self::Strike => "<s>".to_owned(),
            Self::Code => "<code>".to_owned(),
            Self::Link(None) => format!("<a{LINK_ATTRIBUTES}>"),
            Self::Link(Some(href)) => format!(r#"<a{LINK_ATTRIBUTES} href="{}">"#, escape_html(href)),
        }
    }

    fn closing_tag(&self) -> &'static str {
        match self {
            Self::Bold => "</strong>",
            Self::Italic => "</em>",
            Self::Strike => "</s>",
            Self::Code => "</code>",
            Self::Link(_) => "</a>",
        }
    }
}

fn marks_of(node: &Value) -> Vec<Mark> {
    let marks = node["marks"].as_array().map(Vec::as_slice).unwrap_or_default();

    marks.iter().filter_map(Mark::parse).collect()
}

/// Whether browsers would treat the link as one of the allowed protocols or as a relative URL,
/// using the same DOMPurify pattern as Tiptap.
fn is_allowed_link(href: &str) -> bool {
    static ALLOWED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i-u)^(?:(?:https?|ftps?|mailto|tel|callto|sms|cid|xmpp):|[^a-z]|[a-z0-9+.\-]+(?:[^a-z+.\-:]|$))")
            .expect("the link pattern is valid")
    });

    // Browsers ignore these characters inside a URL's protocol...
    let is_ignored = |c: char| matches!(c, '\0'..='\x20' | '\u{A0}' | '\u{1680}' | '\u{180E}' | '\u{2000}'..='\u{2029}' | '\u{205F}' | '\u{3000}');
    let sanitized: String = href.chars().filter(|c| !is_ignored(*c)).collect();

    ALLOWED.is_match(sanitized.as_bytes())
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace("'", "&#039;")
}

fn plain_text(nodes: &[Value]) -> String {
    let texts: Vec<String> = nodes
        .iter()
        .map(|node| match children(node) {
            [] => node["text"].as_str().unwrap_or_default().to_owned(),
            nodes => plain_text(nodes),
        })
        .collect();

    texts.join("\n\n")
}

fn trim(text: &str) -> &str {
    text.trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\0' | '\x0B'))
}

/// Counts words as PHP's `str_word_count` does: runs of ASCII letters, apostrophes, and hyphens.
fn count_words(text: &str) -> usize {
    let text = text.trim_start_matches(['\'', '-']);
    let text = text.strip_suffix('-').unwrap_or(text);

    text.split(|c: char| !(c.is_ascii_alphabetic() || c == '\'' || c == '-'))
        .filter(|word| !word.is_empty())
        .count()
}

fn excerpt(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut width = 0;
    let end = text.char_indices().find(|(_, c)| {
        width += display_width(*c);
        width > EXCERPT_WIDTH
    });

    match end {
        Some((end, _)) => format!("{}...", text[..end].trim_end()),
        None => text,
    }
}

/// Wide characters, such as CJK and emoji, take two columns.
fn display_width(c: char) -> usize {
    use unicode_width::UnicodeWidthChar;

    if c.width() == Some(2) { 2 } else { 1 }
}
