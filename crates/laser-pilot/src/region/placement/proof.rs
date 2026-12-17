//! @ref LLP 0047.010.003#revision — only numbers enter the replay.
//! Keep requests and the proposed live names in separate tables.
use super::{Places, Tag};
use crate::region::{
    Region,
    isa::{Mode, Op, Test, VECTOR, Width},
};

// Independent of the numeric encoder. A change in operand order can
// leave the whole set of dependencies unchanged.
fn scalar(op: Op) -> String {
    let role = match op {
        Op::Ret => ".ret".into(),
        Op::Branch(Test::Zero(r, w, _), _) => format!(".test {r} {}", w.bytes() * 8),
        Op::Branch(Test::BitZero(r, k, _), _) => {
            format!(".test {r} {}", if k < 32 { 32 } else { 64 })
        }
        // Test::Bit consumes a condition flag. Only BitZero and Zero
        // test a physical general register in this instruction subset.
        Op::Branch(Test::Always | Test::Bit(..), _) => ".jump".into(),
        Op::Move(d, _) => format!(".move {d}"),
        Op::AddImm(d, a, _) | Op::Sub(d, a, ..) => format!(".unary {d} {a} 8"),
        Op::Lsr(d, a, _) => format!(".unary {d} {a} 4"),
        Op::Bits(_, Width::X, d, a, b) | Op::Lsl(d, a, b) | Op::Add(d, a, b, _) => {
            format!(".binary {d} {a} {b}")
        }
        Op::Cmp(a, b) => format!(".compare {a} (some {b})"),
        Op::Cmn(a, _) => format!(".compare {a} none"),
        Op::Memory(m) if m.a < VECTOR => {
            let other = m
                .pair()
                .map(|b| format!("(some {b})"))
                .unwrap_or_else(|| "none".into());
            let mode = match m.mode {
                Mode::Post => 1,
                Mode::Offset => 2,
                Mode::Pre => 3,
            };
            format!(
                ".access {} {} {} {other} {} {mode}",
                m.load, m.bytes, m.a, m.base
            )
        }
        Op::Lanes(_)
        | Op::Extract(..)
        | Op::Insert(..)
        | Op::Splat(..)
        | Op::Bits(..)
        | Op::Memory(_) => return "none".into(),
    };
    format!("some ({role})")
}
use std::fmt::Write;

fn tags(ids: &[Tag]) -> Vec<usize> {
    ids.iter().map(|t| t.0).collect()
}

impl Places {
    pub fn model(&self, proof: &mut String) {
        if self.active() {
            const PLACEMENT: &str =
                include_str!("../../../../../lean/LaserCheck/LaserCheck/RegionPlacement.lean");
            proof.push_str(
                PLACEMENT
                    .strip_prefix("import LaserCheck.RegionBlocks\n")
                    .expect("model import"),
            );
        }
    }

    pub fn emit(&self, g: &Region<'_>, proof: &mut String) {
        let operands = g
            .code
            .iter()
            .map(|i| scalar(i.op))
            .collect::<Vec<_>>()
            .join(", ");
        let inputs = g.bindings.iter().map(|p| p.0).collect::<Vec<_>>();
        let outputs = g.outputs.iter().map(|p| p.0).collect::<Vec<_>>();
        writeln!(proof, "def assignedInputs : List Nat := {inputs:?}\ndef assignedOutputs : List Nat := {outputs:?}").unwrap();
        let mut locations = vec![0; self.names.len()];
        for t in self.names.values() {
            locations[t.index() - 1] = t.reg();
        }
        let named = self
            .facts
            .iter()
            .map(|f| tags(&f.named))
            .collect::<Vec<_>>();
        let before = self
            .facts
            .iter()
            .map(|f| tags(&f.before))
            .collect::<Vec<_>>();
        writeln!(
            proof,
            "def allocation : Placement := ⟨{locations:?}, {:?}, {:?}, [{operands}], {named:?}⟩",
            tags(&self.bindings),
            tags(&self.results)
        )
        .unwrap();
        writeln!(proof, "def neededNames : List (List Nat) := {before:?}").unwrap();
        proof.push_str(
            "theorem placedABI : allocation.convention assignedInputs assignedOutputs := by decide +kernel\ntheorem assignment : allocation.valid image graph neededNames := by decide +kernel\n",
        );
    }
}
