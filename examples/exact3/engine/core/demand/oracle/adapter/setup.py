"""Bypass the demand group's Rust bodies with the K port: demand.rs, edges.rs
and phases.rs are replaced, and bindings.rs keeps everything but its
dependency order and staging rule, which are K. The journal
gains the two conversions of its touch stamp that the adapter needs."""
from pathlib import Path
import shutil
here = Path(__file__).parent
src = Path("workspace/engine/core/src")
shutil.copyfile(here/"demand.rs", src/"demand.rs")
shutil.copyfile(here/"edges.rs", src/"demand/edges.rs")
shutil.copyfile(here/"phases.rs", src/"demand/phases.rs")
# The layout group's adapter adds the same conversions; add them once when
# both adapters run on one tree.
if "fn k_words(self)" not in (src/"journal.rs").read_text():
    with (src/"journal.rs").open("a") as f:
        f.write("""
impl TouchStamp {
    pub(crate) fn k_words(self) -> [u64; 2] {
        [self.turn.0, self.watermark as u64]
    }
    pub(crate) fn from_k(turn: u64, watermark: u64) -> Self {
        Self { turn: DedupStamp(turn), watermark: watermark as usize }
    }
}
""")
shutil.copyfile(here/"bindings.rs", src/"demand/bindings.rs")
