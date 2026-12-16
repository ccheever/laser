// Reserve diagnostic space up to the ABI limit. Near the end of the
// range an ordinary document still fits, even if a longer error would not.
fn scan_capacity(len: usize) -> Result<usize, Error> {
    u32::try_from(len)
        .map(|n| n.saturating_add(192) as usize)
        .map_err(|_| Error::at(1, "SVG input exceeds the u32 buffer range"))
}

fn next_capacity(current: usize) -> Result<usize, Error> {
    let n = current.saturating_mul(2).min(u32::MAX as usize);
    if n > current { Ok(n) } else { Err(Error::at(1, "SVG rows exceed the u32 buffer range")) }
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
