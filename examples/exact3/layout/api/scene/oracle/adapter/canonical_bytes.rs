use crate::scene_wire as w;
use scene_k as k;
fn append(out: &mut Vec<u8>, encode: impl Fn(&mut [u8]) -> Result<u64, k::LaserError>) {
    let n = u32::try_from(encode(&mut []).unwrap()).expect("scene encoding exceeds u32") as usize;
    let at = out.len();
    out.resize(at.checked_add(n).unwrap(), 0);
    assert_eq!(encode(&mut out[at..]).unwrap(), n as u64);
}
impl LineRecord {
    pub fn encode_into(&self, out: &mut Vec<u8>) {
        let data = w::line(self);
        append(out, |dst| k::la_line_record_encode_into(&data, dst));
    }
}
impl CanonicalTree {
    pub fn to_bytes(&self) -> Vec<u8> {
        let data = w::tree(self);
        let mut bytes = vec![];
        append(&mut bytes, |dst| k::la_canonical_tree_to_bytes(&data, dst));
        bytes
    }
}
impl LayoutReceipt {
    pub fn to_bytes(&self) -> Vec<u8> {
        let ops: Vec<_> = self.ops.iter().flat_map(w::operation).collect();
        let mut bytes = vec![];
        append(&mut bytes, |dst| {
            k::la_layout_receipt_to_bytes(
                w::opt(self.base_root.map(|v| v.0)),
                self.new_root.0,
                &ops,
                dst,
            )
        });
        bytes
    }
}
