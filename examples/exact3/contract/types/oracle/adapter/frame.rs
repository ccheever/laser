use crate::{Ref, Ty};
use ct_ffi::frame::ffi as k;
use std::sync::Mutex;

// The unported caller reads names directly and retypes values in place.
// K keeps stable indices into that payload vector.
#[derive(Debug)]
pub(crate) struct Frame {
    pub(crate) names: Vec<(String, Ref, Ty)>,
    pub(crate) region: bool,
    text: Vec<u8>,
    words: Mutex<Vec<u32>>,
}

impl Clone for Frame {
    fn clone(&self) -> Self {
        Self {
            names: self.names.clone(),
            region: self.region,
            text: self.text.clone(),
            words: Mutex::new(self.words.lock().unwrap().clone()),
        }
    }
}

pub(crate) fn key(bytes: &mut Vec<u8>, name: &str) -> u32 {
    let at = u32::try_from(bytes.len()).unwrap();
    bytes.extend_from_slice(&u32::try_from(name.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(name.as_bytes());
    at
}

fn encode(text: &mut Vec<u8>, entry: &(String, Ref, Ty), pos: usize) -> [u32; 4] {
    let (kind, slot) = match entry.1 {
        Ref::Slot(i) => (0, i),
        Ref::Derive(i) => (1, i),
        Ref::Resource(i) => (2, i),
        Ref::Mutation(i) => (3, i),
        Ref::Action(i) => (4, i),
        Ref::Prop(i) => (5, i),
        Ref::Param(i) => (6, i),
        Ref::Item(i) => (7, i),
        Ref::Index(i) => (8, i),
        Ref::Bound(i) => (9, i),
        Ref::Local(i) => (10, i),
    };
    [key(text, &entry.0), kind, slot, u32::try_from(pos).unwrap()]
}

pub(crate) fn words(n: usize) -> usize {
    let size = k::ct_frame_space(u32::try_from(n).unwrap()).unwrap();
    assert_ne!(size, 0);
    size as usize
}

impl Frame {
    pub(crate) fn new(names: Vec<(String, Ref, Ty)>, region: bool) -> Self {
        let mut text = Vec::new();
        let entries: Vec<_> = names
            .iter()
            .enumerate()
            .flat_map(|(i, e)| encode(&mut text, e, i))
            .collect();
        let mut loan = vec![0; words(names.len())];
        assert_eq!(
            k::ct_frame_new(&mut loan, region as u32, &text, &entries),
            Ok(0)
        );
        Self {
            names,
            region,
            text,
            words: Mutex::new(loan),
        }
    }

    pub(crate) fn find(&self, name: &str) -> Option<usize> {
        let mut w = self.words.lock().unwrap();
        assert_eq!(k::ct_frame_prepare(&mut w, &self.text), Ok(0));
        let pos = k::ct_frame_find(&w, &self.text, 0, name.as_bytes()).unwrap();
        if pos == u32::MAX {
            return None;
        }
        Some(usize::try_from(pos).unwrap())
    }

    pub(crate) fn push_name(&mut self, entry: (String, Ref, Ty)) {
        let w = self.words.get_mut().unwrap();
        w.resize(words(self.names.len() + 1), 0);
        let [name, kind, index, ty] = encode(&mut self.text, &entry, self.names.len());
        assert_eq!(
            k::ct_frame_push_name(w, &self.text, name, kind, index, ty),
            Ok(0)
        );
        self.names.push(entry);
    }
}
