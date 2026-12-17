//! @ref LLP 0047.010.004#revision — include both numeric images
//! in the same obligation as the expanded graph and its live names.
use super::{Layout, Region};
use std::fmt::Write;

impl Layout {
    pub fn model(&self, proof: &mut String) {
        const MODEL: &str =
            include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionCalls.lean");
        proof.push_str(
            MODEL
                .strip_prefix("import LaserCheck.RegionPlacement\n")
                .expect("private calls import"),
        );
    }

    pub fn emit(&self, g: &Region<'_>, proof: &mut String) {
        let live = g
            .report
            .instructions
            .iter()
            .map(|i| i.live)
            .collect::<Vec<_>>();
        writeln!(proof, "def linkedImage : Words := {:?}", self.words).unwrap();
        proof.push_str("def routines : List Private.Routine := [\n");
        for r in &self.routines {
            let c = &r.contract;
            writeln!(
                proof,
                "⟨{}, {}, {}, {}, {:?}, {:?}, {:?}⟩,",
                r.base, r.size, c.inputs, c.writes, c.tags, c.ordered, c.defined
            )
            .unwrap();
        }
        proof.push_str("]\ndef calls : List Private.Call := [\n");
        for c in &self.calls {
            writeln!(proof, "⟨{}, {}, {:?}⟩,", c.save, c.procedure, c.requested).unwrap();
        }
        writeln!(
            proof,
            "]\ndef layout : Private.Layout := ⟨{:?}, routines, calls, {live:?}⟩",
            self.at
        )
        .unwrap();
        proof.push_str("theorem mappedCalls : Private.valid layout allocation image linkedImage graph := by decide +kernel\n");
    }
}
