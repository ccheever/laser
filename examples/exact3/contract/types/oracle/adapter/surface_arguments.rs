use super::{ComponentTypes, Sink, Ty};
use contract_syntax::Span;
use ct_ffi::surface_arguments::ffi as k;
#[path = "ct_ty.rs"]
mod wire;

#[derive(Clone)]
pub(super) struct SurfaceArguments {
    words: Vec<u32>,
    bytes: Vec<u8>,
    payloads: Vec<Vec<Ty>>,
}
impl Default for SurfaceArguments {
    fn default() -> Self {
        Self {
            words: vec![0, 0],
            bytes: Vec::new(),
            payloads: Vec::new(),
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
        let id = u32::try_from(s.payloads.len()).unwrap();
        let encoded = wire::args(&args);
        s.words.resize(2 + (id as usize + 1) * 8, 0);
        s.bytes.resize(s.words[1] as usize + encoded.len(), 0);
        assert_eq!(
            k::ct_sink_surface_arguments(&mut s.words, &mut s.bytes, 1, &key, &encoded, id),
            Ok(0)
        );
        s.bytes.truncate(s.words[1] as usize);
        if s.words[0] > id {
            s.payloads.push(args);
        }
    }
}
impl ComponentTypes {
    /// The published argument types when all visits agreed.
    pub fn surface_arguments(&self, instance: u32, span: Span) -> Option<&[Ty]> {
        let id =
            k::ct_component_types_surface_arguments(&self.surfaces.words, &key(instance, span))
                .unwrap();
        if id == u32::MAX {
            return None;
        }
        Some(&self.surfaces.payloads[id as usize])
    }
}

// Display the published map in the same order as its Rust counterpart.
impl std::fmt::Debug for SurfaceArguments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut map = f.debug_map();
        for row in self.words[2..].chunks_exact(8).take(self.words[0] as usize) {
            let key = (row[0], Span::at(row[1], row[2], row[3], row[4]));
            let value = self.payloads.get(row[5] as usize);
            map.entry(&key, &value);
        }
        map.finish()
    }
}
