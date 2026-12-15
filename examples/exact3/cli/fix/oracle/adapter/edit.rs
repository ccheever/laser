use exact_diag::FileEdit;
pub(crate) fn encode(edits: &[&FileEdit]) -> Vec<u8> {
    fn count(d: &mut Vec<u8>, n: usize) {
        d.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
    fn text(d: &mut Vec<u8>, s: &str) {
        count(d, s.len());
        d.extend(s.as_bytes());
    }
    let mut out = Vec::new();
    count(&mut out, edits.len());
    for edit in edits {
        text(&mut out, &edit.revision);
        count(&mut out, edit.replacements.len());
        for r in &edit.replacements {
            out.extend((r.start as u64).to_le_bytes());
            out.extend((r.end as u64).to_le_bytes());
            text(&mut out, &r.text);
        }
    }
    out
}
