//! @ref LLP 0049.012.009#revision — one interpretation of the row
//! result for the actual typed turn and the linked word checker.
use super::*;
use crate::prove_asm::image::Evidence;

pub(super) fn emit(
    model: &mut Model,
    roots: &BTreeMap<String, compare::Root>,
    schedule: &schedule::LoopSchedule,
    image: &Evidence,
) -> Result<()> {
    let root = roots
        .get(&schedule.root)
        .filter(|r| r.scheduled && r.inputs == [VIEW] && r.result == WORD && schedule.stride == 4)
        .ok_or("--require-linked-fold needs a four-word fold from Slice[u64] to u64")?;
    let Some((slot, leaf)) = &root.fold_packet else {
        return Err("--require-linked-fold needs a single reachable packet".into());
    };
    let ns = if root.side == Side::Live { "Live." } else { "" };
    let block = format!("{ns}block{slot}");
    let defs = root
        .definitions
        .iter()
        .chain(std::iter::once(leaf))
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let width = schedule.width;
    let split = schedule.split.is_some();
    let script = &mut model.script;
    script.push_str(include_str!("linked.lean"));
    script.push_str(include_str!("bounds.lean"));
    writeln!(
        script,
        r#"
namespace Fold
def image : Image.Code :=
  let p := {block}.program
  ⟨#{:?}, {}, p.code, p.registers.headD 31, p.outputs.headD 31, {}, {width}, {split}⟩
def packetShape : Bool :=
  let p := {block}.program
  p.registers == [image.input] && p.outputs == [image.output] && p.code == {:?} &&
  p.arity == 1 && p.layout == [(8,32)] && !p.leaf && p.stores.isNone &&
  p.xWrites == (1 <<< image.output) && p.vWrites < 256 && !p.readsFlags && !p.writesFlags

set_option maxRecDepth 16000
set_option maxHeartbeats 3000000
theorem shape : packetShape = true := by decide +kernel
theorem starts : (Image.establish image).isSome = true := by decide +kernel"#,
        image.words, image.header, image.zero, image.packet
    )
    .unwrap();
    for i in 0..width.div_ceil(2) {
        writeln!(
            script,
            "theorem tails{i} : Image.pair image {} = true := by decide +kernel",
            i * 2
        )
        .unwrap();
    }
    writeln!(
        script,
        "theorem checked : Image.Checked image := by
  apply Image.checked image _ starts
  intro i h
  change 2*i < {width} at h"
    )
    .unwrap();
    for i in 0..width.div_ceil(2) {
        writeln!(
            script,
            "  by_cases e{i} : i = {i}\n  · subst i; exact tails{i}"
        )
        .unwrap();
    }
    script.push_str("  omega\nend Fold\n");
    let theorem = include_str!("fold.lean.in")
        .replace("@NS@", ns)
        .replace("@TURN@", &format!("{}_turn0", root.body))
        .replace("@ENTRY@", &root.entry)
        .replace("@BLOCK@", &block)
        .replace("@MODE@", &image.zero.to_string())
        .replace("@DEFS@", &defs);
    script.push_str(&theorem);
    for claim in [
        "shape",
        "checked",
        "packet",
        "folded",
        "malformed",
        "Image.no_wrap",
        "Image.transfer_window",
    ] {
        model.reports.push(format!("Fold.{claim}"));
    }
    let kind = if image.zero { "zero" } else { "raw" };
    write!(model.bindings,
        r#""linked_fold":{{"root":{},"symbol":{},"address":{},"image_blake3":"{}","words":{},"header_word":{},"packet":{slot},"observation":"{kind}","width":{width},"split":{split},"entry_check":"Fold.checked","window":"Fold.Image.transfer_window","range":"Fold.Image.no_wrap","shape":"Fold.shape","value":"Fold.folded","malformed":"Fold.malformed","scope":"entry-only symbolic replay; assumes Arm64 semantics, valid borrowed array, u32 length and sufficient logical fuel","checker_soundness_proved":false,"call_site_verified":false}},"#,
        jstr(&schedule.root),jstr(&image.symbol),image.address,image.digest,image.words.len(),image.header).unwrap();
    Ok(())
}
