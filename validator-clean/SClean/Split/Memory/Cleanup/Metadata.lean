import SClean.BlockShapeSound
import SClean.Split.Memory.Cleanup.LoadMode

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] These additional finite facts concern graph geometry and read
mode only. They do not assert machine-state equality. The guard edge is
restricted to the actual source comparison block.
-- @ref LLP 0002.003#34-producers — expose exact graph and load-mode facts needed by the global value induction.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def controlInputs (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .compareBranch _ _ rt _ | .testBranch _ rt _ _ => decide (rt.toNat < 31 ∧ rt.toNat ≠ 30)
  | _ => true

def branchAligned (index : Nat) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .branch _ offset | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset =>
    decide ((BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0)
  | _ => true

def childPresent (context index : Nat) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .branch true _ => (Demand.child context index).isSome
  | _ => true

def blockMetadata (block : BlockData.Block) : Bool :=
  block.source.zipIdx.all (fun (instruction,offset) =>
    controlInputs instruction && branchAligned (block.start+offset) instruction && childPresent block.context (block.start+offset) instruction) &&
  (Demand.rowAt block.context (block.stop-1)).successors.all (fun next =>
    if next.2 = 4991 then decide (block.start = 4982 ∧ block.stop = 4991 ∧ next.1 = block.context) else true) &&
  (if block.start ≤ 4996 ∧ 4996 < block.stop then decide (block.start = 4991 ∧ block.stop = 4999) else true)

def additionalCheck (index : Nat) : Bool :=
  match BlockData.blocks[index]? with
  | some block => blockMetadata block && LoadMode.check index
  | none => false

def additionalChunk (chunk : Nat) : Bool :=
  (Array.range (min 16 (901-16*chunk))).all (fun offset => additionalCheck (16*chunk+offset))

theorem metadata_row (block : BlockData.Block) (checked : blockMetadata block = true)
    (offset : Nat) (bound : offset < block.source.size) :
    controlInputs block.source[offset] = true ∧ branchAligned (block.start+offset) block.source[offset] = true ∧
      childPresent block.context (block.start+offset) block.source[offset] = true := by
  simp only [blockMetadata,Bool.and_eq_true] at checked
  have row := Array.all_eq_true.mp checked.1.1 offset (by simpa only [Array.size_zipIdx] using bound)
  have facts : (controlInputs block.source[offset] = true ∧ branchAligned (block.start+offset) block.source[offset] = true) ∧ childPresent block.context (block.start+offset) block.source[offset] = true := by
    simpa only [Array.getElem_zipIdx,Nat.zero_add,Bool.and_eq_true] using row
  exact ⟨facts.1.1,facts.1.2,facts.2⟩

theorem incoming_guard (block : BlockData.Block) (checked : blockMetadata block = true)
    (next : Nat × Nat) (member : next ∈ (Demand.rowAt block.context (block.stop-1)).successors)
    (guard : next.2 = 4991) : block.start = 4982 ∧ block.stop = 4991 ∧ next.1 = block.context := by
  simp only [blockMetadata,Bool.and_eq_true] at checked
  have edge := List.all_eq_true.mp checked.1.2 next member
  simpa only [guard,↓reduceIte,decide_eq_true_eq] using edge

theorem pool_block (block : BlockData.Block) (checked : blockMetadata block = true)
    (lower : block.start ≤ 4996) (upper : 4996 < block.stop) :
    block.start = 4991 ∧ block.stop = 4999 := by
  simp only [blockMetadata,Bool.and_eq_true] at checked
  simpa only [if_pos (show block.start ≤ 4996 ∧ 4996 < block.stop from ⟨lower,upper⟩),decide_eq_true_eq] using checked.2

#print axioms metadata_row
end SClean.Split.Memory.Cleanup
