// A host cursor lends one primitive, object or list at a time. K asks for
// each child by slot. No offsets into the whole graph cross the ABI.
use crate::bridge::k;
pub(crate) struct Stream {
    state: [u8; 104],
    pending: Vec<u8>,
}
impl Stream {
    fn new(kind: u32) -> Self {
        let mut h = Self {
            state: [0; 104],
            pending: Vec::new(),
        };
        assert_eq!(k::gm_stream_start(kind, &mut h.state), Ok(104));
        h
    }
    fn bytes(&mut self, b: &[u8]) {
        for part in b.chunks(65536) {
            self.pending.extend(part);
            if self.pending.len() >= 65536 {
                assert_eq!(
                    k::gm_sha_chunk(3, false, false, &self.pending, &mut self.state),
                    Ok(104)
                );
                self.pending.clear();
            }
        }
    }
    fn finish(mut self) -> [u8; 32] {
        assert_eq!(
            k::gm_sha_chunk(3, false, true, &self.pending, &mut self.state),
            Ok(32)
        );
        std::array::from_fn(|i| self.state[i])
    }
    fn scalar(&mut self, t: u32, n: u64) {
        let mut b = [0; 8];
        let Ok(len @ 1..=8) = k::gm_stream_cell(t, n, &mut b) else {
            panic!("invalid K scalar")
        };
        self.bytes(&b[..len as usize]);
    }
    fn object(&mut self, t: u32, fields: &[&dyn Lend]) {
        for i in 0..fields.len() {
            let req = request(t, i as u32);
            if req == 0 {
                break;
            }
            fields[(req & 255) as usize].lend(req >> 8, self);
        }
    }
}
fn request(t: u32, i: u32) -> u32 {
    match k::gm_request(t, i) {
        Ok(r) => r,
        Err(e) => panic!("invalid K field request {e:?}"),
    }
}
pub(crate) trait Lend {
    fn lend(&self, t: u32, h: &mut Stream);
}
macro_rules! lend_object {
    ($t:ty,$($field:tt),+) => {impl Lend for $t {
        fn lend(&self,t:u32,h:&mut Stream){h.object(t,&[$(&self.$field),+]);}
    }}
}
macro_rules! primitive {
    ($($t:ty),+) => {$(impl Lend for $t {
        fn lend(&self,t:u32,h:&mut Stream){h.scalar(t,self.put_value(&mut Vec::new()));}
    })+}
}
primitive!(
    u8,
    u32,
    u64,
    bool,
    Stages,
    VertexFormat,
    VertexStep,
    MetalTarget,
    MetalMathMode,
    BindingKind,
    ScalarKind,
    Option<u8>,
    Option<u32>
);
impl Lend for [u8; 32] {
    fn lend(&self, _: u32, h: &mut Stream) {
        h.bytes(self);
    }
}
impl Lend for ShaderKey {
    fn lend(&self, _: u32, h: &mut Stream) {
        h.bytes(&self.0);
    }
}
impl Lend for String {
    fn lend(&self, t: u32, h: &mut Stream) {
        h.scalar(t, self.len() as u64);
        h.bytes(self.as_bytes());
    }
}
impl Lend for [u32; 3] {
    fn lend(&self, t: u32, h: &mut Stream) {
        h.object(t, &[&self[0], &self[1], &self[2]]);
    }
}
lend_object!((u8, u8), 0, 1);
impl<T: Lend + 'static> Lend for Vec<T> {
    fn lend(&self, t: u32, h: &mut Stream) {
        if t == 44 {
            let payload = self as &dyn std::any::Any;
            let mut inner = Stream::new(3);
            if let Some(bytes) = payload.downcast_ref::<Vec<u8>>() {
                inner.bytes(bytes);
            } else if let Some(words) = payload.downcast_ref::<Vec<u32>>() {
                for chunk in words.chunks(16384) {
                    inner.bytes(&crate::bridge::words(chunk));
                }
            } else {
                panic!("unknown K payload type")
            }
            h.bytes(&inner.finish());
        } else {
            lend_slice(self, t, h);
        }
    }
}
fn lend_slice<T: Lend>(values: &[T], t: u32, h: &mut Stream) {
    h.scalar(t, values.len() as u64);
    let op = request(t, 0);
    for v in values {
        v.lend(op, h);
    }
}
pub(crate) fn streamed_layouts(layouts: &[VertexLayout]) -> [u8; 32] {
    let mut h = Stream::new(4);
    lend_slice(layouts, Vec::<VertexLayout>::ID, &mut h);
    h.finish()
}
pub(crate) fn streamed_digest(t: u32, value: &dyn Lend) -> [u8; 32] {
    let mut h = Stream::new(t);
    value.lend(t, &mut h);
    h.finish()
}

// Only the fields read by these queries are lent on large inputs.
pub(crate) fn matches_name(stage: Stages, actual: Stages, name: &[u8], other: &[u8]) -> bool {
    let matches = |a: &[u8], b: &[u8]| {
        k::gm_name_part(
            stage as u32,
            actual as u32,
            name.len() as u64,
            other.len() as u64,
            a,
            b,
        ) == Ok(true)
    };
    matches(&[], &[])
        && name
            .chunks(65536)
            .zip(other.chunks(65536))
            .all(|(a, b)| matches(a, b))
}
pub(crate) fn serves_large(e: &ShaderEntryReflection, layouts: &[VertexLayout]) -> bool {
    e.vertex_inputs.iter().all(|&loc| {
        let matches = |bytes: &[u8]| k::gm_location(e.stage as u32, loc, bytes) == Ok(true);
        matches(&[])
            || layouts.iter().any(|l| {
                l.attributes.chunks(16384).any(|attrs| {
                    let bytes = attrs
                        .iter()
                        .flat_map(|a| a.location.to_le_bytes())
                        .collect::<Vec<_>>();
                    matches(&bytes)
                })
            })
    })
}
pub(crate) fn small<T: Value>(v: &T) -> bool {
    v.extra() < 1 << 20
}
pub(crate) fn small_list<T: Value>(v: &[T]) -> bool {
    T::list_bytes(v) < 1 << 20
}
