//! CSS words. The K parser returns indices into the input or keyword list.
use crate::parse::EASING_FUNCTIONS;
use laser_motion as k;

/// Whether a word has CSS number syntax.
pub fn is_number(word: &str) -> bool {
    k::motion_word_is_number(word.as_bytes()).unwrap()
}

/// Parse a CSS number.
pub fn number(word: &str) -> Option<f64> {
    let n = k::motion_word_number(word.as_bytes()).unwrap();
    n.present.then_some(n.value)
}

/// Return the prefix if the suffix matches.
pub fn strip_unit<'a>(word: &'a str, unit: &str) -> Option<&'a str> {
    let at = k::motion_word_strip_unit(word.as_bytes(), unit.as_bytes()).unwrap();
    word.get(..usize::try_from(at).ok()?)
}

/// Parse seconds or milliseconds.
pub fn time(word: &str) -> Option<f64> {
    let n = k::motion_word_time(word.as_bytes()).unwrap();
    n.present.then_some(n.value)
}

/// Whether a word looks like a time.
pub fn time_like(word: &str) -> bool {
    k::motion_word_time_like(word.as_bytes()).unwrap()
}

/// Return the original keyword from the caller's table.
pub fn keyword<'k>(word: &str, keywords: &[&'k str]) -> Option<&'k str> {
    let mut packed = Vec::new();
    let mut ends = Vec::with_capacity(keywords.len());
    for key in keywords {
        packed.extend_from_slice(key.as_bytes());
        ends.push(u32::try_from(packed.len()).ok()?);
    }
    let index = k::motion_word_keyword(word.as_bytes(), &packed, &ends).unwrap();
    keywords.get(index as usize).copied()
}

/// The public CSS easing keyword order.
pub const EASING_KEYWORDS: [&str; 7] = [
    "linear",
    "ease",
    "ease-in",
    "ease-out",
    "ease-in-out",
    "step-start",
    "step-end",
];

/// Match the function name before the first opening parenthesis.
pub fn easing_call(word: &str) -> Option<&'static str> {
    let i = k::motion_word_easing_call(word.as_bytes()).unwrap();
    EASING_FUNCTIONS.get(i as usize).map(|e| e.0)
}

/// Whether the word names an easing or calls one.
pub fn is_easing(word: &str) -> bool {
    k::motion_word_is_easing(word.as_bytes()).unwrap()
}
