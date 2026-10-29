import SClean.Split.Memory.Source.SourceForm
import SClean.ThresholdGuard

/-!
[observed] Adapted source-only helper from the concurrent sc-clean-safety
lane (local worktree, 2026-10-28). [inferred] Independently checked here for
the memory proof; no other lane row or row proof is imported.

[inferred] Check incoming edges to the guard's interior, including untaken
branches that the cleanup removes. Indirect returns are handled separately
by the source saved-link invariant.
-- @ref LLP 0002.003#34-producers — derive guard provenance from actual incoming control edges.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def guardDestination (index : Nat) (offset : Addr) : Bool :=
  let target := (BitVec.ofNat 64 (4*index)+offset).toNat
  if 4*4987 ≤ target ∧ target ≤ 4*4996 then decide (target = 4*(index+1)) else true

def guardPredecessorRow (index : Nat) : Bool :=
  match Position.source index with
  | .branch _ offset | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset =>
    guardDestination index offset
  | .branchReg register returned => decide (register = 30 ∧ returned = true)
  | instruction => Recipe.sequential instruction

def guardPredecessorChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all fun offset =>
    guardPredecessorRow (64*chunk+offset)

theorem guard_predecessor_chunks : (Array.range 141).all guardPredecessorChunk = true := by decide +kernel

theorem guard_predecessor_row (index : Nat) (bound : index < 8985) :
    guardPredecessorRow index = true := by
  have chunkBound : index/64 < 141 := by omega
  have checked := Array.all_eq_true.mp guard_predecessor_chunks (index/64) (by simpa using chunkBound)
  rw [Array.getElem_range] at checked
  have offsetBound : index%64 < min 64 (8985-64*(index/64)) := by omega
  have row := Array.all_eq_true.mp checked (index%64) (by simpa using offsetBound)
  rw [Array.getElem_range] at row
  simpa only [show 64*(index/64)+index%64 = index by omega] using row

def notCall : Arm64.Instr → Bool
  | .branch true _ => false
  | _ => true

theorem guard_not_calls : (Array.range 10).all (fun offset => notCall (Position.source (4986+offset))) = true := by decide +kernel

theorem guard_not_call (index : Nat) (lower : 4986 ≤ index) (upper : index ≤ 4995)
    (offset : Addr) : Position.source index ≠ .branch true offset := by
  have checked := Array.all_eq_true.mp guard_not_calls (index-4986) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range,show 4986+(index-4986) = index by omega] at checked
  intro actual
  rw [actual] at checked
  contradiction

end SClean.Split.Memory.Source
