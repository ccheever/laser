//! @ref LLP 0046.042#revision — an independent portable packet.
//! Only numeric slots, effect bits and the checked words enter Lean.
use super::{Bridge, MEMORY, Terms, portable};
use crate::machine::proof::{ReverseEvidence, Selection};
use laser_ir::IrFunction;
use laser_syntax::compact::{MachineLocation::Lane, ReverseLoop};
use std::fmt::Write;

pub(crate) const MODEL: &str = include_str!("../../../../lean/LaserCheck/LaserCheck/Reverse.lean");

pub(crate) fn packet(
    index: usize,
    script: &mut String,
    f: &IrFunction,
    spec: &ReverseLoop,
) -> Result<Selection, String> {
    let mut terms = Terms::default();
    let step = portable::step(f, spec, &mut terms)?;
    // Insertion IDs make this a topological order, even with shared
    // subexpressions. No entries come from native decoding.
    if terms.0.len() > 256 {
        return Err("reverse proof requires at most 256 portable terms".into());
    }
    let mut nodes = vec![(0, 0, 0); terms.0.len()];
    for (node, id) in terms.0 {
        nodes[id - (MEMORY + 16)] = node;
    }
    let mut results = step.state;
    results.extend(step.columns.into_iter().flatten());
    let words = spec.words().to_vec();
    let edits = spec.edits().to_vec();
    let lanes = spec.lanes();
    let bridge = Bridge::new(spec);
    writeln!(script,
        "\ndef reverse{index} : Laser.Reverse.Packet := ⟨{lanes}, {edits:?}, {nodes:?}, {results:?}, ⟨{:?}, {}, {}, {:?}, {:?}, {}⟩, {words:?}⟩",
        bridge.columns, bridge.lo, bridge.hi, bridge.args, bridge.outputs, bridge.stride).unwrap();
    writeln!(
        script,
        r#"set_option linter.unusedSimpArgs false in
set_option maxRecDepth 4096 in
set_option maxHeartbeats 1600000 in
theorem result{index}_@TAG@ : Laser.Reverse.Claim reverse{index} := by
  apply Laser.Reverse.prove
  decode_reverse
  refine ⟨rfl, ?_⟩
  intro s r
  simp only [List.map_cons, List.map_nil, Laser.Reverse.eval,
    Laser.Reverse.maskLeft, Laser.Reverse.maskRight, BitVec.and_comm,
    BitVec.or_comm, BitVec.xor_comm]
#print axioms result{index}_@TAG@"#
    )
    .unwrap();
    let outputs = (0..lanes).map(|i| Lane(i / 2, i % 2)).collect::<Vec<_>>();
    Ok(Selection {
        function: f.name.clone(),
        words,
        reverse: Some(ReverseEvidence {
            edits,
            displaced: laser_ir::site_ids::function_site_ids(f),
        }),
        guarded_sites: vec![],
        bytes: 0,
        layout: vec![],
        registers: outputs.clone(),
        site_inputs: vec![],
        outputs,
        stores: None,
    })
}
