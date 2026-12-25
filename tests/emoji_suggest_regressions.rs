//! Composer `:shortcode` extract / replace / filter regressions.

use zalo_rust::gui::emoji_suggest::{
    extract_active_emoji_query, filter_emoji_shortcodes, replace_active_emoji_in_text,
};

#[test]
fn extract_requires_three_chars_including_colon() {
    assert!(extract_active_emoji_query(":").is_none());
    assert!(extract_active_emoji_query(":s").is_none());
    let (pos, q) = extract_active_emoji_query(":so").expect(":so opens");
    assert_eq!(pos, 0);
    assert_eq!(q, "so");
}

#[test]
fn extract_allows_token_stuck_to_prior_text() {
    let (pos, q) = extract_active_emoji_query("Hello!:wa").expect("Hello!:wa");
    assert_eq!(pos, "Hello!".len());
    assert_eq!(q, "wa");

    let (pos, q) = extract_active_emoji_query("Hello! :wa").expect("spaced form");
    assert_eq!(pos, "Hello! ".len());
    assert_eq!(q, "wa");
}

#[test]
fn extract_suppresses_url_schemes() {
    assert!(extract_active_emoji_query("http://").is_none());
    assert!(extract_active_emoji_query("https://example.com").is_none());
    assert!(extract_active_emoji_query("see http://foo").is_none());
}

#[test]
fn extract_ignores_completed_shortcode() {
    // Closing colon is the last `:`; empty query after it is not active.
    assert!(extract_active_emoji_query(":sob:").is_none());
    assert!(extract_active_emoji_query("hi :wave:").is_none());
}

#[test]
fn replace_swaps_active_query_for_glyph() {
    let (text, cursor) = replace_active_emoji_in_text("Hello!:wa", None, "👋").expect("replace");
    assert_eq!(text, "Hello!👋");
    assert_eq!(cursor, "Hello!👋".chars().count());
}

#[test]
fn watch_suggestion_uses_emoji_presentation() {
    let hits = filter_emoji_shortcodes("watch");
    let watch = hits
        .iter()
        .find(|c| c.shortcode == "watch")
        .expect("watch shortcode");
    assert!(
        watch.glyph.contains('\u{fe0f}'),
        "text-default watch must carry U+FE0F so Twemoji paints, got {:?}",
        watch.glyph
    );
}

#[test]
fn filter_prefers_prefix_matches() {
    let hits = filter_emoji_shortcodes("so");
    assert!(
        !hits.is_empty(),
        "expected gemoji shortcodes starting with so"
    );
    assert!(
        hits.iter().any(|c| c.shortcode.starts_with("so")),
        "expected a starts_with hit, got {:?}",
        hits.iter()
            .map(|c| c.shortcode.as_str())
            .collect::<Vec<_>>()
    );
    // Prefix hits must come before contains-only hits.
    if let Some(first_non_prefix) = hits.iter().position(|c| !c.shortcode.starts_with("so")) {
        assert!(
            hits[first_non_prefix..]
                .iter()
                .all(|c| !c.shortcode.starts_with("so")),
            "contains-only hits must not be followed by a prefix hit, got {:?}",
            hits.iter()
                .map(|c| c.shortcode.as_str())
                .collect::<Vec<_>>()
        );
    }
}
