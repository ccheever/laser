import STune.Split.Safety.ControlMeaning
import STune.Split.Safety.OriginComplete

/-! [inferred] Typed control-map facts are extracted without unfolding literal
images in generic ISA proofs. Branch decisions remain a separate semantic
obligation of the checked guard interpretation.
-- @ref LLP 0002.003#34-producers — connect control recipes to exact mapped displacements.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks
  SClean.Position.point Certificate.point Certificate.kept Certificate.source Certificate.target

namespace ControlFacts

def shape (index : Nat) (old : Instr) (proposed : Option Instr) : Bool :=
  match old,proposed with
  | .branch link off,some (.branch other new) => decide (link = other ∧ new = Certificate.displacement index off)
  | .branchCond cond off,some (.branchCond other new) => decide (cond = other ∧ new = Certificate.displacement index off)
  | .compareBranch w nonzero _ off,some (.compareBranch other nz _ new) => decide (w = other ∧ nonzero = nz ∧ new = Certificate.displacement index off)
  | .compareBranch _ _ _ off,some (.branchCond _ new) => decide (new = Certificate.displacement index off)
  | .testBranch nonzero _ bit off,some (.testBranch nz _ other new) => decide (nonzero = nz ∧ bit = other ∧ new = Certificate.displacement index off)
  | .branchReg rn ret,some (.branchReg other same) => decide (rn = other ∧ ret = same)
  | .adr false _ off,some (.adr false _ new) => decide (new = Certificate.displacement index off)
  | .adr false ..,none => true
  | .branch ..,_ | .branchCond ..,_ | .compareBranch ..,_ | .testBranch ..,_ | .branchReg ..,_ | .adr ..,_ => false
  | _,_ => true

theorem checked (cursor : Cursor) (instruction : Instr) (actual : Local.sourceOption cursor.index = some instruction) :
    shape (SClean.Position.point cursor.index) instruction (Local.targetOption cursor.index) = true := by
  have checked := control_checked (SClean.Position.point cursor.index) (clean_index_bound cursor.index cursor.bounds.2.2)
  change shape (SClean.Position.point cursor.index) (Certificate.source (SClean.Position.point cursor.index))
    (Certificate.selected (SClean.Position.point cursor.index)) = true at checked
  rw [(source_candidate cursor.index instruction actual).2,←selected_eq cursor.index instruction actual] at checked
  exact checked

theorem branch_target (cursor : Cursor) (link : Bool) (offset : Addr)
    (actual : Local.sourceOption cursor.index = some (.branch link offset)) :
    ∃ newOffset, Local.targetOption cursor.index = some (.branch link newOffset) ∧
      newOffset = Certificate.displacement (SClean.Position.point cursor.index) offset := by
  have mapped := checked cursor (.branch link offset) actual
  cases selected : Local.targetOption cursor.index with
  | none => rw [selected] at mapped; contradiction
  | some instruction =>
    rw [selected] at mapped
    cases instruction with
    | branch other newOffset =>
      have same : link = other ∧ newOffset = Certificate.displacement (SClean.Position.point cursor.index) offset := of_decide_eq_true mapped
      cases same.1
      exact ⟨newOffset,rfl,same.2⟩
    | _ => contradiction

theorem return_target (cursor : Cursor) (actual : Local.sourceOption cursor.index = some (.branchReg 30 true)) :
    Local.targetOption cursor.index = some (.branchReg 30 true) := by
  have mapped := checked cursor (.branchReg 30 true) actual
  cases selected : Local.targetOption cursor.index with
  | none => rw [selected] at mapped; contradiction
  | some instruction =>
    rw [selected] at mapped
    cases instruction with
    | branchReg register returned =>
      have same : (30 : Reg) = register ∧ true = returned := of_decide_eq_true mapped
      cases same.1
      cases same.2
      rfl
    | _ => contradiction

def offset : Instr → Option Addr
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => some off
  | _ => none

theorem guard_form (instruction : Instr) (values : Nat → Term) (guard : Symbolic.Guard)
    (checked : Guards.guard instruction values = some guard) :
    ControlForm instruction ∧ ∃ off, offset instruction = some off := by
  cases instruction with
  | branchCond condition off => exact ⟨.flags condition off,off,rfl⟩
  | compareBranch width nonzero register off => exact ⟨.compare width nonzero register off,off,rfl⟩
  | testBranch nonzero register bit off => exact ⟨.test nonzero register bit off,off,rfl⟩
  | _ => simp only [Guards.guard,Symbolic.guard] at checked; contradiction

theorem displacement (cursor : Cursor) (instruction other : Instr) (off newOff : Addr)
    (actual : Local.sourceOption cursor.index = some instruction) (selected : Local.targetOption cursor.index = some other)
    (sourceOffset : offset instruction = some off) (targetOffset : offset other = some newOff) :
    newOff = Certificate.displacement (SClean.Position.point cursor.index) off := by
  have mapped := checked cursor instruction actual
  rw [selected] at mapped
  cases instruction <;> simp only [offset] at sourceOffset
  all_goals first | contradiction | skip
  all_goals cases sourceOffset
  all_goals cases other <;> simp only [offset] at targetOffset
  all_goals first | contradiction | skip
  all_goals cases targetOffset
  all_goals dsimp only [shape] at mapped
  all_goals first | exact of_decide_eq_true mapped | exact (of_decide_eq_true mapped).2 | exact (of_decide_eq_true mapped).2.2 | contradiction

theorem needed (instruction : Instr) (off : Addr) (sourceOffset : offset instruction = some off)
    (live out memoryLive memoryOut : List Nat)
    (checked : Live.side (some instruction) live out memoryLive memoryOut = true) :
    ∀ effects, SPromote.Static.effects instruction = some effects → ∀ q ∈ effects.uses, q ∈ live := by
  cases instruction <;> simp only [offset] at sourceOffset
  all_goals first | contradiction | skip
  all_goals intro effects actual q member
  all_goals
    have inputs := (Bool.and_eq_true_iff.mp checked).2
    rw [actual] at inputs
    exact subset_sound _ _ inputs q member

end ControlFacts
end STune.Split.Safety
