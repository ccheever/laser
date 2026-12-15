//! K localization interface.
use crate::strings::{call, fill, number, text, wire::*};
use std::collections::{BTreeMap, BTreeSet};

// TYPES

fn category(n: u8) -> PluralCategory {
    use PluralCategory::*;
    [Zero, One, Two, Few, Many, Other][n as usize]
}
impl PluralCategory {
    /// K returns a span into the static category vocabulary.
    pub const fn as_str(self) -> &'static str {
        let span = crate::strings::wasm::CATEGORY_SPAN.run([self as u64]);
        CATEGORY_WORDS
            .split_at(span as u32 as usize)
            .0
            .split_at((span >> 32) as usize)
            .1
    }
    /// Parse a category.
    pub fn parse(s: &str) -> Option<Self> {
        let n = call(11, &input(s))[0];
        (n != 255).then(|| category(n))
    }
}
/// Select a cardinal category.
pub fn plural_category(locale: &str, count: i64) -> PluralCategory {
    let mut x = input(locale);
    x.extend(count.to_le_bytes());
    category(call(10, &x)[0])
}

pub(crate) struct Response<'a>(pub(crate) &'a [u8]);
impl Response<'_> {
    pub(crate) fn tag(&mut self) -> u8 {
        let (b, t) = self.0.split_first().unwrap();
        self.0 = t;
        *b
    }
    pub(crate) fn len(&mut self) -> usize {
        let n = number(self.0);
        self.0 = &self.0[4..];
        n
    }
    pub(crate) fn string(&mut self) -> String {
        let n = self.len();
        let (s, t) = self.0.split_at(n);
        self.0 = t;
        text(s.to_vec())
    }
    pub(crate) fn names(&mut self) -> Vec<String> {
        (0..self.len()).map(|_| self.string()).collect()
    }
}
/// Compile the input to a Rust view of the K message.
pub fn compile_message(s: &str) -> Result<CompiledMessage, String> {
    let v = call(14, &input(s));
    let mut r = Response(&v);
    match r.tag() {
        0 => Err(text(r.0.to_vec())),
        1 => Ok(CompiledMessage::Simple(r.string())),
        2 => {
            let selector = r.string();
            let numeric_plural = r.tag() != 0;
            let variants = (0..r.len())
                .map(|_| {
                    let key = match r.tag() {
                        0 => MatchKey::Exact(r.string()),
                        1 => MatchKey::Plural(category(r.tag())),
                        2 => MatchKey::Wildcard,
                        _ => unreachable!(),
                    };
                    CompiledVariant {
                        key,
                        pattern: r.string(),
                    }
                })
                .collect();
            Ok(CompiledMessage::Match {
                selector,
                numeric_plural,
                variants,
            })
        }
        _ => unreachable!(),
    }
}
impl CompiledMessage {
    /// All distinct referenced names.
    pub fn referenced_placeholders(&self) -> BTreeSet<String> {
        Response(&call(15, &compiled(self)))
            .names()
            .into_iter()
            .collect()
    }
    /// Evaluate the selected pattern.
    pub fn evaluate<'v>(
        &self,
        locale: &str,
        value: impl Fn(&str) -> Option<&'v str>,
        limit: usize,
    ) -> Option<String> {
        let mut x = compiled(self);
        string(&mut x, locale);
        x.extend((limit as u64).to_le_bytes());
        loop {
            let mut v = call(26, &x);
            match v.remove(0) {
                0 => return None,
                1 => return fill(&text(v), value, limit),
                2 => {
                    let answer = value(&text(v));
                    x.push(answer.is_some() as u8);
                    if let Some(val) = answer {
                        string(&mut x, val);
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}
/// Ordered catalog issues from K.
pub fn audit_locale_catalogs(
    base: &str,
    tables: &BTreeMap<String, BTreeMap<String, String>>,
    refs: &BTreeSet<String>,
    labels: &BTreeSet<String>,
) -> Vec<CatalogIssue> {
    use CatalogIssue::*;
    let v = call(17, &audit(base, tables, refs, labels));
    let mut r = Response(&v);
    let mut issues = vec![];
    while !r.0.is_empty() {
        let kind = r.tag();
        let locale = r.string();
        let key = r.string();
        issues.push(match kind {
            0 => MissingKey { locale, key },
            1 => UnusedKey { locale, key },
            2 => InvalidMessage {
                locale,
                key,
                error: r.string(),
            },
            3 => PlaceholderMismatch {
                locale,
                key,
                expected: r.names(),
                found: r.names(),
            },
            4 => UntranslatedAxLabel { locale, key },
            _ => unreachable!(),
        })
    }
    issues
}
/// Pseudo-localized output.
pub fn pseudo_localize(s: &str) -> String {
    text(call(13, &input(s)))
}
