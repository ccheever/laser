// Run the three original test bodies a second time under a local name
// binding that observes their arguments, without editing the test source.
mod harvest_arms {
    use super::*;
    include!("original_cases.rs");

    fn computed_string_arm<'a>(e: &'a Expr, scope: &Scope, shapes: &Shapes, rows: &[StyleId], bound: &[Bound<'a>]) -> Option<Span> {
        let expected=super::super::computed_string_arm(e,scope,shapes,rows,bound);
        let mut graph=super::arm_projection::Arms::default();
        graph.push(e,scope,shapes,rows);
        let bytes: Vec<_>=graph.rows.iter().flat_map(|v|v.to_le_bytes()).collect();
        let spans: Vec<_>=graph.spans.iter().flat_map(|s|[s.line,s.col,s.end_col,s.source_id]).flat_map(u32::to_le_bytes).collect();
        let target: Vec<_>=expected.iter().flat_map(|s|[s.line,s.col,s.end_col,s.source_id]).flat_map(u32::to_le_bytes).collect();
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().append(true).open(std::env::var("CL_VALUES_VECTORS").unwrap()).unwrap();
        writeln!(f,"arms\t{}\t{}\t{}",hex(bytes),hex(spans),hex(target)).unwrap();
        expected
    }
}
