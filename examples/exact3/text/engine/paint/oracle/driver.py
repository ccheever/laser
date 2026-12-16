"""Stage the poll adapter, retaining the opaque dependency payloads and test hooks."""
from pathlib import Path

folder = Path(__file__).parent / 'adapter'

def stage(path):
    s=path.read_text()
    def replace(a,b):
        nonlocal s
        assert s.count(a)==1, a
        s=s.replace(a,b)
    def splice(a,b,text,after=''):
        nonlocal s
        start=s.index(a,s.index(after))
        s=s[:start]+text+s[s.index(b,start):]
    replace("pub(super) struct PaintJob {","""use engine_k as k;
pub(super) extern crate te_ink;
pub(super) struct PaintJob {
    ink:PaintBank,
    machine:k::TePaintJob,
    slot_state:k::TePaintSlots,""")
    replace("phase: Phase::Trim,", """phase: Phase::Trim,
            ink:PaintBank::new(first,end,b),
            machine:k::te_paint_open(paint_index(start),paint_index(end),0).unwrap(),
            slot_state:k::TePaintSlots{context:u32::MAX,..Default::default()},""")
    splice("            run: p\n", "            run_start:", "            run: fast::lower(p,p.flow.byte(first)),\n")
    replace("while budget.charge(1) {\n            for _ in 0..STEPS_PER_CHARGE {", """loop {
            let grant=k::te_paint_charge(budget.charge(1)).unwrap();
            if grant==0 {break}
            for _ in 0..grant {""")
    opening=s.index("            Phase::EmitBox {\n                cell,")
    payload=s[opening:s.index("            Phase::EmitPieces =>",opening)]
    emit="\n    fn emit_box_payload(&mut self,p:PreparedRef<'_>){\n        match &mut self.phase {\n"+payload+"            _=>unreachable!()\n        }\n    }\n"
    splice("    fn step(", "    fn place_width(", (folder/'step.rs').read_text()+emit)
    splice("        if !cell.is_outside_line_breaking()", "    fn start_visual(", (folder/'width.rs').read_text(),"    fn place_width(")
    splice("        let c = p.flow.cells[cell];", "    fn emit_glyphs(", (folder/'level.rs').read_text(),"    fn piece_level(")
    splice("        let mut typed = unit(self.used", "        (\n            Line {", """        let m=k::te_paint_metrics(self.ascent,self.descent,self.used,self.aligned,self.available,self.fit_excess,
            self.justification_edges.map_or(0.,|e|e[1]),self.justification_edges.is_some(),empty_inline_line).unwrap();
""")
    splice("                origin: unit(self.aligned", "                selection_extension:", """                origin:LayoutUnit::from_raw(m.origin),
                height:LayoutUnit::from_raw(m.height),baseline:LayoutUnit::from_raw(m.baseline),
                used:LayoutUnit::from_raw(m.width),available:LayoutUnit::from_raw(m.available),
                scrollable_width:LayoutUnit::from_raw(m.scroll),
""")
    replace("            self.used - self.fit_excess,", "            m.used,")
    s=s[:s.index("/// The shaping run that holds cell")]
    splice("                let empty = up.is_none()", "                let sets = self.pieces", (folder/'leaf.rs').read_text())
    splice("                if !bx.culled && !trimmed", "                if let Some(parent) = bx.parent", (folder/'soft.rs').read_text())
    splice("        let baseline = unit(offset,", "            self.phase = Phase::EmitBox {", (folder/'emit.rs').read_text(),"    fn start_emit(")
    splice("        let keep_spaces =", "        let w=&self.width", (folder/'spaces.rs').read_text())
    splice("            .with_trailing_places(", "        );\n    }\n\n    fn start_emit(", """            .with_trailing_places(k::te_paint_trailing(p.settings.applies(PlaceRule::Reset),
                paint_index(self.places),paint_index(self.fit_end),paint_index(self.ink_end),paint_index(self.end)).unwrap()as usize),
""")
    splice("    glyphs: Vec<Glyph>,", "    extent: Extent,", "")
    replace("        glyphs: alloc::vec::IntoIter<Glyph>,","        bank_index: u32,")
    splice("        let slot = &mut self.slots[i - self.start];", "    fn expansion(", (folder/"select.rs").read_text(), "    fn emit_glyphs(")
    splice("        if cell.is_soft_hyphen()", "        let same =", (folder/"decorate.rs").read_text(),"    fn place_width(")
    splice("    spaces: usize,", "    skipped_space:", "    width:k::TePaintWidth,\n")
    splice("    break_spaces_text: bool,", "    content_fits:", "")
    splice("    leading_end: usize,", "    justification_edges:", "")
    splice("    /// Edges on removed", "    glyphs: Vec<PlacedGlyph>", "")
    splice("            spaces: 0,", "            skipped_space:", """            width:k::te_paint_width_open(paint_index(start),paint_index(first),paint_index(end),origin,
                start==0 || p.flow.cells[start-1].is_forced_break(),
                p.styles[0].white_space==WhiteSpace::BreakSpaces).unwrap(),
""")
    splice("            break_spaces_text:", "            content_fits:", "")
    splice("            prefix_spaces: if", "            justification_edges:", "")
    replace("            fit_excess: 0.,\n","")
    s=s.replace("self.fit_excess","self.width.excess")
    s=s.replace("fn piece_level(&self,", "fn piece_level(&mut self,")
    s=s.replace("        let empty_inline_line =", """        let count=self.ink.0.seal(0).unwrap();
        assert_eq!(count as usize,self.glyphs.len()+self.atomics.len()+self.placed_pieces.len()+self.text_ranges.len());
        let empty_inline_line =""")
    s=s.replace("self.alignment.as_ref().map_or(*baseline", "self.alignment.as_mut().map_or(*baseline")
    replace("atomics: Vec<PlacedAtomic>,","atomics: Vec<k::TePlacedAtomic>,")
    replace("atomics: core::mem::take(&mut self.atomics),", """atomics: core::mem::take(&mut self.atomics).into_iter().map(|a|PlacedAtomic{
                    node:NodeKey{index:a.node_index,generation:a.node_generation},
                    source:a.source_start as usize..a.source_end as usize,
                    inline:LayoutUnit::from_raw(a.inline_pos),top:LayoutUnit::from_raw(a.top),
                    size:LayoutSize{width:LayoutUnit::from_raw(a.width),height:LayoutUnit::from_raw(a.height)}}).collect(),""")
    path.write_text(s+'\n'+(folder/'index.rs').read_text()+(folder/'bank.rs').read_text())
