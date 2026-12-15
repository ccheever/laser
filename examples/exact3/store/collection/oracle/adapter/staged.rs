struct Staged {
    state: [u64; 10],
    digest: [u8; 32],
    marks: Marks,
    writes: Option<Writes>,
}
impl Staged {
    fn new(next: Checkpoint, plan: &[u64], writes: Option<Writes>, marks: Marks) -> Self {
        let mut state = [0; 10];
        assert!(k::col_page_stage(&next.words(), plan, writes.is_none(), &mut state).unwrap());
        Self {
            state,
            digest: next.rows,
            marks,
            writes,
        }
    }
}
