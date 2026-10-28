import SPromote.BatchChecks

/-!
[inferred] Bind proposed local certificates to the actual typed inline image.
These checks do not discharge indirect-memory framing or whole-function calls.
-- @ref LLP 0002.003#118-s4-the-route — run a sound local checker on the quoted ordinary-promotion instance.
-/
namespace SPromote.InstanceCheck
open Static Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem source_code_eq : sourceCode.toList = SInline.inlineRecipeImage.intentions := by snapshot_rfl
theorem source_code_size : sourceCode.size = 8967 := by decide +kernel
theorem row_count : rows.size = 8967 := by decide +kernel

theorem all_blocks_checked : blocks.all blockCheck = true := BatchChecks.all_blocks_checked

theorem block_layout : blocks.zipIdx.all (fun pair =>
    pair.1.start == 64*pair.2 &&
    pair.1.code.size == min 64 (sourceCode.size-64*pair.2) &&
    pair.1.rows.size == pair.1.code.size) = true := by decide +kernel

#eval show IO Unit from do
  let badShape := rows.filter (fun row => !rowShape row)
  let badLive := rows.filter (fun row => !rowLive row)
  IO.println s!"Candidate local checks: {rows.size} rows; shape failures {badShape.size}, live-placement failures {badLive.size}"
  for row in badShape.take 12 do
    IO.println s!"shape mismatch at {row.index}: {repr sourceCode[row.index]?}; proposed uses {row.uses}, definitions {row.definitions}; actual {repr (sourceCode[row.index]?.bind effects)}"
  unless badShape.isEmpty && badLive.isEmpty do throw (IO.userError "local certificate mismatch")

end SPromote.InstanceCheck
