//! Runtime bridge to the migration library.
use crate::{Span, SyntaxError};
use migration_ffi as k;
mod press;

pub(crate) struct Edit {
    start: Span,
    end: Span,
    text: String,
}

impl Edit {
    pub(crate) fn new(start: Span, end: Span, text: impl Into<String>) -> Self {
        Self { start, end, text: text.into() }
    }
}

/// Dispatch this migration operation to K.
pub fn is_retired(id: &str) -> bool {
    k::cs_is_retired(id.as_bytes()).unwrap()
}

/// Dispatch this migration operation to K.
pub fn is_slate_legacy(id: &str) -> bool {
    k::cs_is_slate_legacy(id.as_bytes()).unwrap()
}

fn pack(edits: &[Edit]) -> (Vec<u32>, Vec<u8>) {
    let mut spans = Vec::new();
    let mut text = Vec::new();
    for e in edits {
        spans.extend([e.start.line, e.start.col, e.end.line, e.end.end_col,
                      u32::try_from(e.text.len()).unwrap()]);
        text.extend(e.text.as_bytes());
    }
    (spans, text)
}

/// Dispatch this migration operation to K.
pub fn retired_edits(src: &str) -> Vec<(usize, usize, String)> {
    let (_, edits) = crate::parser::parsed_with_edits(src, 0);
    let (spans, text) = pack(&edits);
    let mut rows = vec![0; 4 * edits.len()];
    let n = k::cs_retired_edits(src.as_bytes(), &spans, &text, &mut rows).unwrap();
    rows[..4*n as usize].chunks_exact(4).map(|r| {
        (r[0] as usize, r[1] as usize, String::from_utf8(text[r[2] as usize..r[3] as usize].to_vec()).unwrap())
    }).collect()
}

fn apply(src: &str, edits: &[Edit], marks: Option<&mut crate::fmt_slate::Boundaries>) -> String {
    let (spans, text) = pack(edits);
    let mut out = vec![0; src.len()+text.len()];
    let mut trace = vec![0; if marks.is_some() && !edits.is_empty() { 4*edits.len()+4 } else { 0 }];
    let n = k::cs_apply_edits(src.as_bytes(), &spans, &text, marks.is_some(), &mut trace, &mut out).unwrap();
    assert_ne!(n, u32::MAX);
    if let Some(map) = marks {
        for pair in trace.chunks_exact(2) {
            map.mark(pair[0] as usize, pair[1] as usize);
        }
    }
    out.truncate(n as usize);
    String::from_utf8(out).unwrap()
}

pub(crate) fn apply_edits(src: &str, edits: Vec<Edit>) -> String {
    apply(src, &edits, None)
}

// The service loop only answers the outstanding K request.
/// Dispatch this migration operation to K.
pub fn migrate(src: &str) -> Result<String, Vec<SyntaxError>> {
    let mut source = std::borrow::Cow::Borrowed(src);
    let mut edits = Vec::new();
    let mut errors: Vec<SyntaxError> = Vec::new();
    let mut corrected = String::new();
    let mut after = String::new();
    let mut file = None;
    let mut repairs = crate::fmt_slate::Boundaries::default();
    let mut state = [0; 3];
    let mut reply = 0;
    loop {
        let mut ids = Vec::new();
        let ends: Vec<u32> = errors.iter().map(|e| {
            ids.extend_from_slice(e.id.as_bytes());
            u32::try_from(ids.len()).unwrap()
        }).collect();
        let mut keep = vec![0; ends.len()];
        let op = k::cs_migrate(reply, &ids, &ends, source.as_bytes(), corrected.as_bytes(),
                               &mut state, &mut keep).unwrap();
        if reply == 1 {
            errors = keep[..state[1] as usize].iter().map(|&i| errors[i as usize].clone()).collect();
        }
        match op {
            1 => {
                let (parsed, rows) = crate::parser::parsed_with_edits(&source, 0);
                errors = parsed.err().map(|p| p.errors).unwrap_or_default();
                edits = rows;
            }
            2 => source = std::borrow::Cow::Owned(crate::fmt_slate::rewrite_legacy(src)),
            3 => corrected = apply(&source, &edits, Some(&mut repairs)),
            4 => match crate::parse(&corrected) {
                Ok(f) => file = Some(f),
                Err(e) => errors = vec![e],
            },
            5 => match press::rewrite(&corrected, file.as_ref().unwrap()) {
                Ok(s) => after = s,
                Err(es) => errors = es,
            },
            6 => after = crate::parser::shorten_optional_types(after),
            7 => match crate::fmt::format(&after) {
                Ok(s) => after = s,
                Err(e) => errors = vec![e],
            },
            8 => errors = crate::parse(&after).err().into_iter().collect(),
            9 => repairs.restore_errors(&source, &corrected, &mut errors),
            10 => crate::fmt_slate::authored_errors(src, &mut errors),
            11 => return Err(errors),
            12 => return Ok(after),
            _ => panic!("rejected migration service reply {reply}"),
        }
        reply = op;
    }
}
