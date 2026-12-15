// The scan needs space for a diagnostic even when all input bytes
// contribute to a single name. Check this before allocating the loan.
fn scan_capacity(len: usize) -> Result<usize, Error> {
    u32::try_from(len).ok().and_then(|n| n.checked_add(192))
        .map(|n| n as usize)
        .ok_or_else(|| Error::at(1, "SVG input exceeds the u32 buffer range"))
}

pub fn parse(text: &str) -> Result<Document, Error> {
    lower::parse(text.as_bytes())
}
impl Document {
    pub fn islands(&self) -> bool {
        let mut rows = Vec::new();
        for op in &self.ops {
            match op {
                SvgOp::CreateView { id, node_type } => rows.extend([1, *id, *node_type as u32]),
                SvgOp::SetStyle { id, patch } => {
                    rows.extend([2, *id, (!patch.filter.is_none()) as u32])
                }
                _ => {}
            }
        }
        ffi::svg_islands(&rows, &mut vec![0; 4 * self.ops.len()]).unwrap()
    }
}
