import SClean.Demand

/-!
[inferred] Check the source-relative destinations needed by the semantic
control lemmas. The check contains no branch predicates or target-state
assumptions; actual selection is proved from interpreted live values.
-- @ref LLP 0002.003#34-producers — bind relative control arithmetic to the literal source instructions.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

def destinationCheck (index : Nat) (offset : Addr) : Bool :=
  decide ((BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 ∧
    (BitVec.ofNat 64 (4*index)+offset).toNat < 4*8985)

def controlShape (index : Nat) : Bool :=
  match Position.source index with
  | .branch _ offset | .branchCond _ offset =>
    decide (index+1 < 8985) && destinationCheck index offset
  | .compareBranch _ _ register offset | .testBranch _ register _ offset =>
    decide (index+1 < 8985) && destinationCheck index offset && decide (register.toNat < 30)
  | .branchReg register returned => decide (register = 30 ∧ returned = true)
  | _ => decide (index+1 < 8985)

set_option maxHeartbeats 0 in
theorem control_shapes : (List.range 8985).all controlShape = true := by
  decide +kernel

def callChildCheck (block : BlockData.Block) : Bool :=
  match Position.source (block.stop-1) with
  | .branch true _ => (Demand.child block.context (block.stop-1)).isSome
  | _ => true

set_option maxHeartbeats 0 in
theorem call_children : BlockData.blocks.all callChildCheck = true := by
  decide +kernel

attribute [local irreducible] SPromote.Target.bundle Position.source

theorem control_shape (index : Nat) (bound : index < 8985) : controlShape index = true :=
  List.all_eq_true.mp control_shapes index (List.mem_range.mpr bound)

theorem destination_checked (index : Nat) (offset : Addr) (checked : destinationCheck index offset = true) :
    (BitVec.ofNat 64 (4*index)+offset).toNat =
      4*((BitVec.ofNat 64 (4*index)+offset).toNat/4) ∧
    (BitVec.ofNat 64 (4*index)+offset).toNat/4 < 8985 := by
  simp only [destinationCheck,decide_eq_true_eq] at checked
  omega

#print axioms control_shapes
end SClean.Split.Control
