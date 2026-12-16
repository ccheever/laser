use super::{ComponentTypes, Sink, Ty};
use contract_syntax::Span;
use ct_ffi::surface_arguments::ffi as k;
use std::sync::OnceLock;
#[path = "ct_ty.rs"]
mod wire;

#[derive(Clone)]
pub(super) struct SurfaceArguments {
    words: Vec<u32>,
    bytes: Vec<u8>,
    // Public references are materialized from K rows only on demand.
    published: Vec<OnceLock<Box<[Ty]>>>,
}
impl Default for SurfaceArguments {
    fn default() -> Self {
        Self {
            words: vec![0, 0],
            bytes: Vec::new(),
            published: Vec::new(),
        }
    }
}
impl PartialEq for SurfaceArguments {
    fn eq(&self, other: &Self) -> bool {
        k::ct_surface_equal(&self.words, &self.bytes, &other.words, &other.bytes).unwrap()
    }
}
fn key(instance: u32, s: Span) -> [u32; 5] {
    [instance, s.line, s.col, s.end_col, s.source_id]
}
impl Sink {
    pub(super) fn surface_arguments(&mut self, instance: u32, span: Span, args: Vec<Ty>) {
        let key = key(instance, span);
        let Some(s) = &mut self.surfaces else {
            assert_eq!(
                k::ct_sink_surface_arguments(&mut [], &mut [], 0, &key, &[], 0),
                Ok(0)
            );
            return;
        };
        let id = s.words[0];
        let encoded = wire::args(&args);
        s.words.resize(2 + (id as usize + 1) * 8, 0);
        s.bytes.resize(s.words[1] as usize + encoded.len(), 0);
        assert_eq!(
            k::ct_sink_surface_arguments(&mut s.words, &mut s.bytes, 1, &key, &encoded, id),
            Ok(0)
        );
        s.bytes.truncate(s.words[1] as usize);
        if s.words[0] > id {
            s.published.push(OnceLock::new());
        }
    }
}
impl ComponentTypes {
    /// The published argument types when all visits agreed.
    pub fn surface_arguments(&self, instance: u32, span: Span) -> Option<&[Ty]> {
        self.surfaces.get(&key(instance, span))
    }
}
impl SurfaceArguments {
    fn get(&self, site: &[u32]) -> Option<&[Ty]> {
        let id = k::ct_component_types_surface_arguments(&self.words, site).unwrap();
        if id == u32::MAX {
            return None;
        }
        Some(self.published[id as usize].get_or_init(|| {
            let mut rows = vec![0; 16];
            loop {
                let n = k::ct_surface_types(&self.words, site, &self.bytes, &mut rows).unwrap();
                if n == u32::MAX - 1 {
                    rows.resize(rows.len() * 2, 0);
                    continue;
                }
                assert_ne!(n, u32::MAX);
                return wire::materialize(&self.bytes, &rows[..n as usize]);
            }
        }))
    }
}

// Display the published map in the same order as its Rust counterpart.
impl std::fmt::Debug for SurfaceArguments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut map = f.debug_map();
        for row in self.words[2..].chunks_exact(8).take(self.words[0] as usize) {
            let key = (row[0], Span::at(row[1], row[2], row[3], row[4]));
            let value = self.get(&row[..5]);
            map.entry(&key, &value);
        }
        map.finish()
    }
}
