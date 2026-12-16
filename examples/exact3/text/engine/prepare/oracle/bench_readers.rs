// Public only in the scratch release examples, identical on both sides.
impl PreparedCore {
    pub fn te_readers_measure(&self) -> u64 {
        let mut total=0u64;
        for (i,b) in self.breaks.iter().enumerate() {
            for f in [BreakFilter::Layout,BreakFilter::MaxContent,BreakFilter::MinContent] {
                total+=self.next_filtered_break(i,f) as u64;
            }
            total+=self.allowed_with(b,Joining::WholeRun) as u64;
            total+=self.spaced_hyphen(0,self.flow.index(b.byte())).map_or(0,|h|h.cell as u64+1);
        }
        total
    }
}
