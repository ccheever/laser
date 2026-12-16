use crate::{ct_ty as wire, Ref, Ty};
use ct_ffi::frame::ffi as k;
use std::sync::{Mutex, OnceLock};

// A frozen Rust view supports the public borrowing API and the
// original read-only field accesses. All edits target the K loan.
#[derive(Debug)]
pub(crate) struct Published {
    pub(crate) names: Vec<(String, Ref, Ty)>,
}

#[derive(Debug)]
pub(crate) struct Frame {
    published: OnceLock<Published>,
    pub(crate) region: bool,
    text: Vec<u8>,
    words: Mutex<Vec<u32>>,
}

impl Clone for Frame {
    fn clone(&self) -> Self {
        Self {
            published: OnceLock::new(),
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

fn payload(text: &mut Vec<u8>, t: &Ty) -> u32 {
    let at = u32::try_from(text.len()).unwrap();
    let bytes = wire::args(std::slice::from_ref(t));
    text.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    text.extend(bytes);
    at
}

fn encode(text: &mut Vec<u8>, entry: &(String, Ref, Ty)) -> [u32; 4] {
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
    [key(text, &entry.0), kind, slot, payload(text, &entry.2)]
}

pub(crate) fn words(n: usize) -> usize {
    let size = k::ct_frame_space(u32::try_from(n).unwrap()).unwrap();
    assert_ne!(size, 0);
    size as usize
}

impl Frame {
    pub(crate) fn new(names: Vec<(String, Ref, Ty)>, region: bool) -> Self {
        let mut text = Vec::new();
        let entries: Vec<_> = names.iter().flat_map(|e| encode(&mut text, e)).collect();
        let mut loan = vec![0; words(names.len())];
        assert_eq!(
            k::ct_frame_new(&mut loan, region as u32, &text, &entries),
            Ok(0)
        );
        Self {
            published: OnceLock::new(),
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
        w.resize(words(w[1] as usize + 1), 0);
        let [name, kind, index, ty] = encode(&mut self.text, &entry);
        assert_eq!(
            k::ct_frame_push_name(w, &self.text, name, kind, index, ty),
            Ok(0)
        );
        self.published.take();
    }

    pub(crate) fn retype(&mut self, index: usize, value: Ty) {
        let at = payload(&mut self.text, &value);
        let w = self.words.get_mut().unwrap();
        assert_eq!(
            k::ct_frame_retype(w, &self.text, index.try_into().unwrap(), at),
            Ok(0)
        );
        self.published.take();
    }
}
impl std::ops::Deref for Frame {
    type Target = Published;
    fn deref(&self) -> &Self::Target {
        self.published.get_or_init(|| {
            let w = self.words.lock().unwrap();
            let mut rows = vec![0; 16];
            let mut meta = [0; 4];
            let names = (0..w[1])
                .map(|index| {
                    let n = loop {
                        let count =
                            k::ct_frame_binding(&w, &self.text, index, &mut meta, &mut rows)
                                .unwrap();
                        if count == u32::MAX - 1 {
                            rows.resize(2 * rows.len(), 0);
                            continue;
                        }
                        assert_ne!(count, u32::MAX);
                        break count as usize;
                    };
                    let start = meta[0] as usize;
                    let name = std::str::from_utf8(&self.text[start..start + meta[1] as usize])
                        .unwrap()
                        .to_owned();
                    let ctor: fn(u32) -> Ref = match meta[2] {
                        0 => Ref::Slot,
                        1 => Ref::Derive,
                        2 => Ref::Resource,
                        3 => Ref::Mutation,
                        4 => Ref::Action,
                        5 => Ref::Prop,
                        6 => Ref::Param,
                        7 => Ref::Item,
                        8 => Ref::Index,
                        9 => Ref::Bound,
                        10 => Ref::Local,
                        _ => unreachable!(),
                    };
                    let mut types = wire::materialize(&self.text, &rows[..n]).into_vec();
                    assert_eq!(types.len(), 1);
                    (name, ctor(meta[3]), types.pop().unwrap())
                })
                .collect();
            Published { names }
        })
    }
}
