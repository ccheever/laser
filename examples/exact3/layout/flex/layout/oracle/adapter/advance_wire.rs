impl Layout {
    fn advance_input(&self, parent: &BoxStyle, op: u32) -> [u32; 168] {
        let line = if op == 27 {
            self.lines.last()
        } else if self.line < self.lines.len() {
            Some(&self.lines[self.line])
        } else {
            None
        };
        let item = if op == 29 || op == 30 {
            self.items.get(self.i)
        } else {
            None
        };
        let mut d = [0; 168];
        d[..156].copy_from_slice(&self.line_input(line, item, &[]));
        let [tag, offer] = availability(self.space.available[self.c.main]);
        d[156..].copy_from_slice(&[
            self.extras
                .as_ref()
                .is_some_and(|e| !e.positioned.is_empty()) as u32,
            self.extras
                .as_ref()
                .is_some_and(|e| !e.pending_oof.is_empty()) as u32,
            self.ratio_block_floor as u32,
            self.fast as u32,
            parent.flex_wrap as u32,
            tag,
            offer,
            item.is_some_and(|it| it.final_id.is_some()) as u32,
            2,
            self.targets.get(self.i).map_or(0, |t| t.size.raw() as u32),
            0,
            0,
        ]);
        d
    }
}
fn phase_tag(p: &Phase) -> u32 {
    match p {
        Phase::CheckText { .. } => 0,
        Phase::ResumeCheck => 1,
        Phase::InlineSize => 2,
        Phase::InlineSizeAnswer => 3,
        Phase::Collect => 4,
        Phase::Base => 5,
        Phase::BaseFitAnswer(..) => 6,
        Phase::BaseAnswer(_) => 7,
        Phase::Line => 8,
        Phase::Minimum => 9,
        Phase::MinimumFitAnswer(_) => 10,
        Phase::MinimumAnswer => 11,
        Phase::Resolve => 12,
        Phase::Cross => 13,
        Phase::CrossFitAnswer(_) => 14,
        Phase::CrossAnswer(_) => 15,
        Phase::Pack => 16,
        Phase::Place => 17,
        Phase::PlaceAnswer => 18,
        Phase::Descendants => 19,
        Phase::Positioned => 20,
        Phase::ResolvePositioned => 21,
        Phase::PositionedDescendants => 22,
        Phase::Finish => 23,
    }
}
