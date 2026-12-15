use crate::ah_k as k;
// The session retains only backing storage. K owns the current extent,
// the next growth request and publication of each completed section.
#[derive(Clone, Debug)]
pub(crate) struct Frame {
    words: [u32; 3],
    bytes: Vec<u8>,
}
impl Default for Frame {
    fn default() -> Self {
        Self {
            words: [0; 3],
            bytes: Vec::new(),
        }
    }
}
impl Frame {
    pub(crate) fn new() -> Self {
        Self {
            words: [0; 3],
            bytes: vec![0; 16384],
        }
    }
    fn clear(&mut self) {
        assert!(k::ah_buffer_begin(&mut self.words).unwrap());
    }
    fn reserve(&mut self, n: usize) -> usize {
        loop {
            let at = k::ah_buffer_reserve(
                &mut self.words,
                self.bytes.len().try_into().unwrap(),
                n.try_into().unwrap(),
            )
            .unwrap();
            assert_ne!(at, u64::MAX);
            if at >> 32 == 0 {
                return at as usize;
            }
            self.bytes.resize((at >> 32) as usize, 0);
        }
    }
    fn extend(&mut self, bytes: &[u8]) {
        self.reserve(bytes.len());
        assert!(k::ah_buffer_write(&mut self.words, &mut self.bytes, bytes).unwrap());
    }
    fn section<T>(&mut self, fill: impl FnOnce(&mut Vec<u8>) -> T) -> T {
        let mut output = Vec::new();
        let reply = fill(&mut output);
        self.extend(&output);
        reply
    }
}
impl std::ops::Deref for Frame {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        let n = k::ah_buffer_view(&self.words, self.bytes.len().try_into().unwrap(), 0).unwrap();
        &self.bytes[..n as usize]
    }
}
impl PartialEq for Frame {
    fn eq(&self, other: &Frame) -> bool {
        self[..] == other[..]
    }
}
impl PartialEq<Frame> for Vec<u8> {
    fn eq(&self, other: &Frame) -> bool {
        self[..] == other[..]
    }
}
impl PartialEq<Vec<u8>> for Frame {
    fn eq(&self, other: &Vec<u8>) -> bool {
        self[..] == other[..]
    }
}
fn put(buf: &mut Frame, n: usize, f: impl FnOnce(&mut [u8]) -> u32) {
    let at = buf.reserve(n);
    let count = f(&mut buf.bytes[at..at + n]);
    assert!(k::ah_buffer_finish(&mut buf.words, count, true).unwrap());
}

pub fn wire_role(role: Role) -> u8 {
    k::ah_delta_wire_role(role as u32, cfg!(exact_canvas_images)).unwrap()
}
pub(crate) fn rgba_to_argb(v: u32) -> u32 {
    k::ah_delta_rgba_to_argb(v).unwrap()
}
fn child_authored_inert(s: &Snapshot, entries: &BTreeSet<u32>, id: u32, parent: bool) -> bool {
    let [p, a, b, c, d] = loan::inert(s, entries, id, parent);
    k::ah_delta_child_inert(p != 0, a != 0, b != 0, c != 0, d != 0).unwrap()
}
fn scroll_extent(s: &Snapshot, ids: &[u32], ox: f32, oy: f32) -> (f32, f32) {
    let x = loan::tree(s, ids, true, false, &[], None);
    let r = k::ah_delta_extent(&x, ox.to_bits(), oy.to_bits(), &mut vec![0; x.len() * 3]).unwrap();
    assert_ne!(r, u64::MAX);
    (f32::from_bits(r as u32), f32::from_bits((r >> 32) as u32))
}
fn push_str(buf: &mut Frame, s: &str) {
    put(buf, s.len() + 4, |b| {
        k::ah_delta_string(s.as_bytes(), b).unwrap()
    })
}
fn encode_motion(buf: &mut Frame, s: &Snapshot, p: Option<&Revision>, nodes: &[(u32, u8)]) {
    let x = loan::motion(s, p, nodes);
    let mut work = vec![0; x[6] as usize];
    put(buf, 8 + 88 * work.len(), |b| {
        k::ah_delta_motion(&x, &mut work, b).unwrap()
    });
}
