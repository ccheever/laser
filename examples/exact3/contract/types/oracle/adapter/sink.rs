use crate::holes::HoleInfo;
use crate::surface_arguments::SurfaceArguments;
use crate::{Ty, TypeError};
use contract_syntax::Span;
use ct_ffi::sink::ffi as k;
use std::collections::BTreeMap;

// The surrounding passes directly retain, append and split errors.
// Lend their current prefix to K on each operation.
#[derive(Debug, Default)]
pub(crate) struct Sink {
    pub(crate) errors: Vec<TypeError>,
    pub(crate) holes: BTreeMap<Span, HoleInfo>,
    pub(crate) surfaces: Option<SurfaceArguments>,
}

fn word(n: usize) -> u32 {
    u32::try_from(n).unwrap()
}

fn entry(e: &TypeError, text: &mut Vec<u8>, id: usize) -> [u32; 10] {
    let at = word(text.len());
    text.extend_from_slice(e.id.as_bytes());
    let msg = word(text.len());
    text.extend_from_slice(e.message.as_bytes());
    let s = e.span;
    [
        at,
        word(e.id.len()),
        msg,
        word(e.message.len()),
        s.line,
        s.col,
        s.end_col,
        s.source_id,
        0,
        word(id),
    ]
}

impl Sink {
    fn submit(&mut self, e: Option<TypeError>, op: u32) -> u32 {
        let mut text = Vec::new();
        let n = self.errors.len();
        let mut words = vec![word(n)];
        for (i, old) in self.errors.iter().enumerate() {
            words.extend(entry(old, &mut text, i));
        }
        words.extend([0; 10]);
        let row = e
            .as_ref()
            .map(|a| entry(a, &mut text, n))
            .unwrap_or_default();
        let ok = u32::from(e.is_none());
        let result = match op {
            0 => u64::from(k::ct_sink_push(&mut words, &text, &row).unwrap()) << 32,
            1 => k::ct_sink_keep(&mut words, &text, &row, ok, 1, 0).unwrap(),
            _ => u64::from(k::ct_sink_keep_unit(&mut words, &text, &row, ok).unwrap()) << 32,
        };
        assert_eq!(result >> 32, 0);
        if words[0] != word(n) {
            assert_eq!(words[0], word(n + 1));
            assert_eq!(words[10 + 10 * n], word(n));
            self.errors.push(e.unwrap());
        }
        result as u32
    }
    pub(crate) fn push(&mut self, e: TypeError) {
        self.submit(Some(e), 0);
    }
    pub(crate) fn keep(&mut self, result: Result<Ty, TypeError>) -> Ty {
        let (v, e) = match result {
            Ok(t) => (Some(t), None),
            Err(e) => (None, Some(e)),
        };
        match self.submit(e, 1) {
            0 => Ty::Unknown,
            1 => v.unwrap(),
            _ => unreachable!(),
        }
    }
    pub(crate) fn keep_unit(&mut self, result: Result<(), TypeError>) {
        self.submit(result.err(), 2);
    }
}
