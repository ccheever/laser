use exact_kernel_style::{PropId, PropValue, StyleProps, style_tree::StyleOp as Op};

// Only the kernel's typed values and patches need a lifetime beyond
// conversion of the current event. The other fields are plain bytes.
pub enum Payload {
    Property(PropId, PropValue),
    Patch(Box<StyleProps>),
}
#[derive(Default)]
pub struct Batch {
    wire: Vec<u8>,
    children: Vec<u32>,
    pub payloads: Vec<Option<Payload>>,
}
impl Batch {
    pub fn is_empty(&self) -> bool {
        self.wire.is_empty()
    }
    pub fn push(&mut self, op: Op) {
        let handle = u32::try_from(self.payloads.len()).unwrap();
        let row = match op {
            Op::CreateView { id, node_type } => [0, id, node_type as u32, 0, 0, 0, 0, 0],
            Op::SetProp { id, prop, value } => {
                self.payloads.push(Some(Payload::Property(prop, value)));
                [1, id, 0, prop as u32, handle, 0, 0, 0]
            }
            Op::SetStyle { id, patch } => {
                self.payloads.push(Some(Payload::Patch(patch)));
                [2, id, 0, 0, 0, handle, 0, 0]
            }
            Op::SetChildren { id, children } => {
                let at = u32::try_from(self.children.len()).unwrap();
                let n = u32::try_from(children.len()).unwrap();
                self.children.extend(children);
                [3, id, 0, 0, 0, 0, at, n]
            }
            Op::AttachRoot { id } => [4, id, 0, 0, 0, 0, 0, 0],
        };
        self.wire.extend(row.into_iter().flat_map(u32::to_le_bytes));
    }
    pub fn finish(&mut self) -> Vec<u8> {
        let mut b = u32::try_from(self.wire.len() / 32)
            .unwrap()
            .to_le_bytes()
            .to_vec();
        b.append(&mut self.wire);
        b.extend(self.children.drain(..).flat_map(u32::to_le_bytes));
        b
    }
}
