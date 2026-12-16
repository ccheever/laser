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
pub(super) struct PaintJob {
    machine:k::TePaintJob,
    slot_state:k::TePaintSlots,""")
    replace("phase: Phase::Trim,", """phase: Phase::Trim,
            machine:k::te_paint_open(start as u32,end as u32,0).unwrap(),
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
    splice("        let keep_spaces =", "        let leading = self.leading_end", (folder/'spaces.rs').read_text())
    splice("            .with_trailing_places(", "        );\n    }\n\n    fn start_emit(", """            .with_trailing_places(k::te_paint_trailing(p.settings.applies(PlaceRule::Reset),
                self.places as u32,self.fit_end as u32,self.ink_end as u32,self.end as u32).unwrap()as usize),
""")
    path.write_text(s)
