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
