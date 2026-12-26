//! Compares the Rust renderer with what the PHP app's `RenderPostBody` returned for the same
//! documents. `tests/fixtures/generate.php` wrote the expected output.

use app::actions::stories::render;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Case {
    name: String,
    document: Value,
    rendered: Rendered,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rendered {
    html: String,
    excerpt: Option<String>,
    reading_time_minutes: u16,
    word_count: usize,
}

fn cases() -> Vec<Case> {
    serde_json::from_str(include_str!("fixtures/rendered-stories.json")).expect("the fixture is valid")
}

#[test]
fn it_renders_every_document_as_the_php_app_does() {
    let cases = cases();
    let mut differences = Vec::new();

    for case in &cases {
        let actual = render(Some(&case.document));
        // PHP writes accented letters in links as named entities, which browsers read the same way.
        let expected_html = case.rendered.html.replace("&eacute;", "é");

        if actual.html != expected_html {
            differences.push(format!(
                "{}\n  php:  {}\n  rust: {}",
                case.name, expected_html, actual.html
            ));
        }

        let actual = (actual.excerpt, actual.reading_time_minutes, actual.word_count);
        let expected = (
            case.rendered.excerpt.clone(),
            case.rendered.reading_time_minutes,
            case.rendered.word_count,
        );

        if actual != expected {
            differences.push(format!("{}\n  php:  {expected:?}\n  rust: {actual:?}", case.name));
        }
    }

    assert!(cases.len() > 400);
    assert!(
        differences.is_empty(),
        "{} of {} documents differ:\n{}",
        differences.len(),
        cases.len(),
        differences.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn it_never_outputs_scripts_or_dangerous_links() {
    for case in cases() {
        let html = render(Some(&case.document)).html.to_lowercase();

        for forbidden in [
            "<script",
            "<iframe",
            "<img",
            " onclick=",
            " onerror=",
            " style=",
            "href=\"javascript:",
        ] {
            assert!(!html.contains(forbidden), "{} rendered {forbidden}: {html}", case.name);
        }
    }
}

#[test]
fn an_empty_story_has_no_excerpt_and_takes_one_minute() {
    for document in [
        None,
        Some(json!({ "type": "doc" })),
        Some(json!({ "type": "doc", "content": [] })),
    ] {
        let rendered = render(document.as_ref());

        assert_eq!(rendered.html, "");
        assert_eq!(rendered.excerpt, None);
        assert_eq!(rendered.reading_time_minutes, 1);
        assert_eq!(rendered.word_count, 0);
    }
}
