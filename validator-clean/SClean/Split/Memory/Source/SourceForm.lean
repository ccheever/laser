import SClean.SafetyShape
import SClean.RegisterPath
import SPromote.ProtectedMemory

/-!
[observed] Adapted source-only helper from the concurrent sc-clean-safety
lane (local worktree, 2026-10-28). [inferred] Independently checked here for
the memory proof; no other lane row or row proof is imported.

[inferred] Source-only return-address analysis can use a coarse set of call
continuations. It does not need the target control row or target values row.
-- @ref LLP 0002.003#34-producers — check actual instruction effects before carrying source return provenance.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def sourceOriginForm (instruction : Arm64.Instr) : Bool :=
  RegisterPath.keeps 6 instruction &&
  match instruction with
  | .branch true _ => true
  | .memory _ size rt rn (.offset offset) =>
    decide (rt.toNat < 31 ∧ rn.toNat < 31 ∧ size ≠ .q) &&
    if rn = 6 then
      decide (size = .x ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904) &&
        (if offset.toNat ∈ SPromote.Context.links then decide (rt = 30) else decide (rt ≠ 30))
    else decide (rt ≠ 30)
  | _ => RegisterPath.keeps 30 instruction && !SafetyShape.writes instruction

def sourceOriginChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all fun offset =>
    sourceOriginForm (Position.source (64*chunk+offset))

theorem source_origin_chunks : (Array.range 141).all sourceOriginChunk = true := by decide +kernel

theorem source_origin_form (index : Nat) (bound : index < 8985) :
    sourceOriginForm (Position.source index) = true := by
  have chunkBound : index/64 < 141 := by omega
  have checked := Array.all_eq_true.mp source_origin_chunks (index/64) (by simpa using chunkBound)
  rw [Array.getElem_range] at checked
  have offsetBound : index%64 < min 64 (8985-64*(index/64)) := by omega
  have row := Array.all_eq_true.mp checked (index%64) (by simpa using offsetBound)
  rw [Array.getElem_range] at row
  simpa only [show 64*(index/64)+index%64 = index by omega] using row

end SClean.Split.Memory.Source
