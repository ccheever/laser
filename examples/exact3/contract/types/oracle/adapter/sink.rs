use crate::holes::HoleInfo;
use crate::surface_arguments::SurfaceArguments;
use crate::{Ty, TypeError};
use contract_syntax::Span;
use ct_ffi::sink::ffi as k;
#[path = "ct_store.rs"]
pub(crate) mod store;

#[derive(Debug, Default)]
pub(crate) struct Sink {
    pub(crate) errors: store::Errors,
    pub(crate) holes: store::Holes,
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
    pub(crate) fn push(&mut self, e: TypeError) {
        self.errors.submit(Some(e), 0);
    }
    pub(crate) fn keep(&mut self, result: Result<Ty, TypeError>) -> Ty {
        let (v, e) = match result {
            Ok(t) => (Some(t), None),
            Err(e) => (None, Some(e)),
        };
        match self.errors.submit(e, 1) {
            0 => Ty::Unknown,
            1 => v.unwrap(),
            _ => unreachable!(),
        }
    }
    pub(crate) fn keep_unit(&mut self, result: Result<(), TypeError>) {
        self.errors.submit(result.err(), 2);
    }
}
