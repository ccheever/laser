//! @ref LLP 0046.042#revision — an independent portable packet.
//! Only numeric slots, effect bits and the checked words enter Lean.
use super::{Bridge, MEMORY, Terms, portable};
use crate::machine::proof::{ReverseEvidence, Selection};
use laser_ir::IrFunction;
use laser_syntax::compact::{MachineLocation::Lane, ReverseLoop};
use std::fmt::Write;

pub(crate) const MODEL: &str = include_str!("../../../../lean/LaserCheck/LaserCheck/Reverse.lean");

struct Transfer {
    nodes: Vec<(u8, usize, usize)>,
    results: Vec<usize>,
    field: Option<usize>,
}

fn transfer(f: &IrFunction, spec: &ReverseLoop, take: bool) -> Result<Transfer, String> {
    let mut terms = Terms::default();
    let step = portable::step(f, spec, &mut terms, take)?;
    if terms.0.len() > 256 {
        return Err("reverse proof requires at most 256 portable terms".into());
    }
    // Keep the checked K source in each indexed operand, independent
    // of the extra base and capacity arguments of the native bridge.
    let start = 512 + 4 * spec.source().unwrap_or(0);
    let id = |v| {
        super::INDEXED
            .iter()
            .position(|&x| x == v)
            .map_or(v, |i| start + i)
    };
    // Topological insertion order, independent of machine decoding.
    let mut nodes = vec![(0, 0, 0); terms.0.len()];
    for ((op, x, y), i) in terms.0 {
        nodes[i - (MEMORY + 16)] = (op, id(x), id(y));
    }
    let results = step
        .state
        .into_iter()
        .chain(step.columns.into_iter().flatten())
        .map(id)
        .collect();
    Ok(Transfer {
        nodes,
        results,
        field: step.field,
    })
}

pub(crate) fn packet(
    index: usize,
    script: &mut String,
    f: &IrFunction,
    spec: &ReverseLoop,
) -> Result<Selection, String> {
    let Transfer {
        nodes,
        results,
        field,
    } = transfer(f, spec, false)?;
    let words = spec.words().to_vec();
    let edits = spec.edits().to_vec();
    let lanes = spec.lanes();
    let bridge = Bridge::new(spec);
    let plain = format!(
        "⟨{lanes}, {edits:?}, {nodes:?}, {results:?}, ⟨{:?}, {}, {}, {:?}, {:?}, {}⟩, {words:?}⟩",
        bridge.columns, bridge.lo, bridge.hi, bridge.args, bridge.outputs, bridge.stride
    );
    let (ns, proof) = if let Some([desc, base, len]) = bridge.indexed {
        let arm = transfer(f, spec, true)?;
        let src = spec.source().ok_or("missing indexed source")?;
        let field = field.ok_or("missing indexed field")?;
        writeln!(script,"\ndef reverse{index} : Laser.Reverse.Indexed.Plan := ⟨{plain}, {:?}, {:?}, {src}, {field}, {desc}, {base}, {len}⟩",
            arm.nodes,arm.results).unwrap();
        (
            "Laser.Reverse.Indexed",
            "decode_indexed\n  refine ⟨by unfold Laser.Reverse.Indexed.Good; decide, ?_, ?_⟩",
        )
    } else {
        writeln!(
            script,
            "\ndef reverse{index} : Laser.Reverse.Packet := {plain}"
        )
        .unwrap();
        ("Laser.Reverse", "decode_reverse")
    };
    writeln!(
        script,
        r#"set_option linter.unusedSimpArgs false in
set_option maxRecDepth 4096 in
set_option maxHeartbeats 1600000 in
theorem result{index}_@TAG@ : {ns}.Claim reverse{index} := by
  apply {ns}.prove
  {proof}
  all_goals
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
            indexed: spec.source(),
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
