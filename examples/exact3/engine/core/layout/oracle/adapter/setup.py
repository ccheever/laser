"""Bypass the layout group's row tree with the K port: layout_seam.rs,
inheritance.rs, runs.rs and session.rs are replaced, and tests.rs is adapted
where it reads a row's fields. The adapter's layout_seam.rs keeps the seam's
types and its turn; three new child modules hold the K row table (k_rows.rs),
the box tree's edits (tree.rs) and the style cascade (cascade.rs). The journal
gains a record of a K row's state (Undo::LayoutK), kept beside the cell images
and trimmed with them, and the two conversions of its touch stamp the adapter
needs. With the protocol group's adapter applied first, the journal's log is
K's, and the K row state takes the log's tag 18."""
from pathlib import Path
import shutil
here = Path(__file__).parent
src = Path("workspace/engine/core/src")
for name, target in [("layout_seam.rs", "layout_seam.rs"), ("inheritance.rs", "layout_seam/inheritance.rs"),
                     ("runs.rs", "layout_seam/runs.rs"), ("session.rs", "layout_seam/session.rs"),
                     ("tests.rs", "layout_seam/tests.rs"), ("k_rows.rs", "layout_seam/k_rows.rs"),
                     ("tree.rs", "layout_seam/tree.rs"), ("cascade.rs", "layout_seam/cascade.rs")]:
    shutil.copyfile(here/name, src/target)

journal = src/"journal.rs"
text = journal.read_text()


def patch(old, new):
    global text
    assert text.count(old) == 1, old
    text = text.replace(old, new)


patch("    Demand(CellId, TouchStamp),\n",
      "    Demand(CellId, TouchStamp),\n    /// A K layout row's state before the turn first touched it.\n    LayoutK(u32, TouchStamp),\n")
patch("    cells: Vec<CellState>,\n",
      "    cells: Vec<CellState>,\n    layout_k: Vec<[u64; crate::layout_seam::K_STATE]>,\n")
patch("    pub(crate) fn reserve_one(&mut self)",
      """    pub(crate) fn before_layout_k(
        &mut self,
        slot: u32,
        image: [u64; crate::layout_seam::K_STATE],
        previous: TouchStamp,
    ) -> Result<(), CoreFault> {
        self.reserve_one()?;
        self.layout_k.try_reserve(1)?;
        self.layout_k.push(image);
        self.record(Undo::LayoutK(slot, previous));
        Ok(())
    }
    pub(crate) fn reserve_one(&mut self)""")
# With the protocol group's adapter on the same tree the journal's log is K's
# (shared/journal.lsrk): the K row state is its tag 18, carried by this writer.
k_log = "core_journal_note" in text
if k_log:
    patch("""        self.retain_records(|tag| !matches!(tag, k_tags::LAYOUT | k_tags::LAYOUT_PAGE));
""", """        self.retain_records(|tag| !matches!(tag, k_tags::LAYOUT | k_tags::LAYOUT_PAGE | k_tags::LAYOUT_K));
        self.layout_k.clear();
""")
    patch("        Undo::Demand(id, previous) => (t::DEMAND, id.0 as u64, 0, previous, Image::None),\n",
          "        Undo::Demand(id, previous) => (t::DEMAND, id.0 as u64, 0, previous, Image::None),\n"
          "        Undo::LayoutK(slot, previous) => (t::LAYOUT_K, u64::from(slot), 0, previous, Image::None),\n")
    patch("        (t::DEMAND, Image::None) => Undo::Demand(CellId(key as usize), previous),\n",
          "        (t::DEMAND, Image::None) => Undo::Demand(CellId(key as usize), previous),\n"
          "        (t::LAYOUT_K, Image::None) => Undo::LayoutK(slot, previous),\n")
else:
    patch("""            .retain(|r| !matches!(r, Undo::Layout(..) | Undo::LayoutPage(_)));
""", """            .retain(|r| !matches!(r, Undo::Layout(..) | Undo::LayoutPage(_) | Undo::LayoutK(..)));
        self.layout_k.clear();
""")
patch("                Undo::LayoutPage(slot) => session.layout.rollback_page(slot)?,\n",
      """                Undo::LayoutPage(slot) => session.layout.rollback_page(slot)?,
                Undo::LayoutK(slot, previous) => session.layout.restore_k(
                    slot,
                    self.layout_k.pop().ok_or(CoreFault::InvalidPlan)?,
                    previous,
                )?,
""")
patch("    cells: usize,\n    pub layout_rows: usize,\n",
      "    cells: usize,\n    layout_k: usize,\n    pub layout_rows: usize,\n")
patch("            cells: self.journal.cells.len(),\n",
      "            cells: self.journal.cells.len(),\n            layout_k: self.journal.layout_k.len(),\n")
patch("        pop_vec(&mut self.journal.cells, w.cells, &mut budget);\n",
      "        pop_vec(&mut self.journal.cells, w.cells, &mut budget);\n        pop_vec(&mut self.journal.layout_k, w.layout_k, &mut budget);\n")
patch("        self.journal.cells.truncate(w.cells);\n",
      "        self.journal.cells.truncate(w.cells);\n        self.journal.layout_k.truncate(w.layout_k);\n")
patch("        trim(&mut j.cells);\n", "        trim(&mut j.cells);\n        trim(&mut j.layout_k);\n")
# The demand group's adapter adds the same conversions; add them once when
# both adapters run on one tree.
if "fn k_words(self)" not in text:
    text += """
impl TouchStamp {
    pub(crate) fn k_words(self) -> [u64; 2] {
        [self.turn.0, self.watermark as u64]
    }
    pub(crate) fn from_k(turn: u64, watermark: u64) -> Self {
        Self { turn: DedupStamp(turn), watermark: watermark as usize }
    }
}
"""
journal.write_text(text)
