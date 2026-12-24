//! Composer `:shortcode` suggestions backed by the `emojis` (gemoji) crate.
//!
//! Glyphs are gated by [`super::color_emoji::paintable_form`] so every hit paints as Twemoji.

use std::sync::OnceLock;

/// Active incomplete `:query` before the caret, if any.
///
/// Returns `(byte_index_of_opening_colon, query_without_colon)`.
/// Requires the full token (`:` + query) to be at least 3 characters; allows any
/// predecessor (e.g. `Hello!:so`); suppresses `://` URL schemes; rejects a token
/// that already contains whitespace or a closing colon.
pub fn extract_active_emoji_query(text: &str) -> Option<(usize, &str)> {
    let colon_idx = text.rfind(':')?;
    let after = &text[colon_idx + 1..];
    if after.starts_with("//") {
        return None;
    }
    if after.is_empty() || after.contains(|c: char| c.is_whitespace()) || after.contains(':') {
        return None;
    }
    if 1 + after.chars().count() < 3 {
        return None;
    }
    if !after
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'-'))
    {
        return None;
    }
    Some((colon_idx, after))
}

/// Replace the active `:query` token at/before `cursor_char` with `glyph`.
pub fn replace_active_emoji_in_text(
    text: &str,
    cursor_char: Option<usize>,
    glyph: &str,
) -> Option<(String, usize)> {
    let cursor_byte = match cursor_char {
        Some(ci) => text
            .char_indices()
            .nth(ci)
            .map(|(b, _)| b)
            .unwrap_or(text.len()),
        None => text.len(),
    };
    let head = &text[..cursor_byte];
    let (colon_pos, _q) = extract_active_emoji_query(head)?;
    let prefix = &text[..colon_pos];
    let suffix = &text[cursor_byte..];
    let new_cursor_char = prefix.chars().count() + glyph.chars().count();
    let new_text = format!("{prefix}{glyph}{suffix}");
    Some((new_text, new_cursor_char))
}

/// `(shortcode, unicode)` pairs for default-skin-tone emoji that Twemoji can paint.
fn catalog() -> &'static [(String, String)] {
    static CATALOG: OnceLock<Vec<(String, String)>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut out = Vec::new();
        for emoji in emojis::iter() {
            let Some(glyph) = super::color_emoji::paintable_form(emoji.as_str()) else {
                continue;
            };
            for code in emoji.shortcodes() {
                out.push((code.to_string(), glyph.clone()));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out.dedup_by(|a, b| a.0 == b.0);
        out
    })
}

/// Max rows shown in the composer popover.
pub(super) const EMOJI_SUGGEST_LIMIT: usize = 20;

/// One suggestion row: gemoji shortcode + Unicode glyph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmojiCandidate {
    pub shortcode: String,
    pub glyph: String,
}

/// Prefix/contains filter over the Twemoji-gated gemoji catalog.
///
/// Ranking: case-insensitive `starts_with` first (stable by shortcode), then `contains`.
pub fn filter_emoji_shortcodes(query: &str) -> Vec<EmojiCandidate> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut starts = Vec::new();
    let mut contains = Vec::new();
    for (code, glyph) in catalog() {
        let lower = code.to_ascii_lowercase();
        if lower.starts_with(&q) {
            starts.push(EmojiCandidate {
                shortcode: code.clone(),
                glyph: glyph.clone(),
            });
        } else if lower.contains(&q) {
            contains.push(EmojiCandidate {
                shortcode: code.clone(),
                glyph: glyph.clone(),
            });
        }
    }
    starts.extend(contains);
    starts.truncate(EMOJI_SUGGEST_LIMIT);
    starts
}
