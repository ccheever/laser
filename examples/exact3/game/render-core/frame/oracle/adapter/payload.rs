impl Mirror {
    pub(crate) fn report_payload(&self, id: Option<crate::PayloadId>) -> &[u8] {
        use crate::frame_contract as c;
        let arg = id.map(|v| c::RcPayloadId {
            index: v.index,
            len: v.len,
            owner: v.owner,
            renderer: v.renderer,
            generation: v.generation,
        }).unwrap_or_default();
        let m = c::RcMirror {
            root: self.state.root,
            stride: self.state.stride,
            elements: self.state.elements,
            bytes: self.state.bytes,
            dirty: self.state.dirty,
        };
        match c::rc_frame_payload(id.is_some(), &arg, &m).unwrap() {
            0 => &[],
            u64::MAX => &self.fill,
            span => &self.data[range(span)],
        }
    }
}
