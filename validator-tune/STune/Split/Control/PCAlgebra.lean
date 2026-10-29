import STune.Split.Control.ControlPC
import STune.Split.Control.LocalPredicates

/-!
[inferred] Branch predicates select actual machine PCs. Coordinate
relocation is used only after interpreting the tested scalar or NZCV value.
-- @ref LLP 0002.003#34-producers — map actual conditional and sequential control transitions.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal bundle SClean.bundle

def branchOffset : Instr → Option Addr
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => some off
  | _ => none

theorem predicate_pc (instruction : Instr) (state : Arm64.State) (off : Addr) (value : Bool)
    (offset : branchOffset instruction = some off) (tested : predicate instruction state = some value) :
    (Arm64.exec instruction state).pc = if value then state.pc+off else state.pc+4 := by
  cases instruction <;> simp only [branchOffset] at offset
  all_goals first | contradiction | cases offset
  all_goals
    simp only [predicate,Option.some.injEq] at tested
    simp only [Arm64.exec,tested]

theorem conditional_shape (index : Nat) (bound : index < 6027) (off : Addr)
    (offset : branchOffset (source index) = some off) : destinationShape index off = true := by
  have shape := row_shape index bound
  generalize actual : source index = instruction at offset shape
  cases instruction <;> simp only [branchOffset] at offset
  all_goals first | contradiction | cases offset
  all_goals
    simp only [rowShape,actual,memoryForm,Bool.true_and,Bool.and_eq_true] at shape
    first | exact shape.2 | exact shape.2.1

theorem conditional_selected (index : Nat) (bound : index < 6027) (off : Addr)
    (offset : branchOffset (source index) = some off) :
    ∃ instruction, selected index = some instruction ∧ branchOffset instruction = some (displacement index off) := by
  have checked := checked_control index bound
  unfold Checker.control at checked
  generalize actual : source index = old at offset checked
  cases old <;> simp only [branchOffset] at offset
  all_goals first | contradiction | cases offset
  all_goals
    cases chosen : selected index with
    | none => simp only [chosen] at checked; contradiction
    | some instruction =>
      rw [chosen] at checked
      cases instruction <;> simp only at checked <;> first | contradiction | skip
      all_goals
        have facts := of_decide_eq_true checked
        refine ⟨_,rfl,?_⟩
        simp_all only [branchOffset,Option.some.injEq,and_true]

theorem selected_return (index : Nat) (bound : index < 6027)
    (actual : source index = .branchReg 30 true) : selected index = some (.branchReg 30 true) := by
  have checked := checked_control index bound
  unfold Checker.control at checked
  rw [actual] at checked
  cases chosen : selected index with
  | none => simp only [chosen] at checked; contradiction
  | some instruction =>
    rw [chosen] at checked
    cases instruction <;> simp only at checked <;> first | contradiction | skip
    rename_i register returned
    have facts : (30 : Reg) = register ∧ true = returned := of_decide_eq_true checked
    rcases facts with ⟨rfl,rfl⟩
    rfl

theorem sequential_target (base : Addr) (index : Nat) (bound : index < 6027)
    (kept : Certificate.kept index = true) :
    base+BitVec.ofNat 64 (4*point index)+4 = base+BitVec.ofNat 64 (4*point (index+1)) := by
  rw [Sound.step index bound,kept]
  simp only [↓reduceIte]
  bv_omega

theorem deleted_target (base : Addr) (index : Nat) (bound : index < 6027)
    (removed : Certificate.kept index = false) :
    base+BitVec.ofNat 64 (4*point index) = base+BitVec.ofNat 64 (4*point (index+1)) := by
  rw [Sound.step index bound,removed]
  simp

theorem conditional_pcs (base : Addr) (index : Nat) (bound : index < 6027)
    (source target : FragmentV1Machine.State) (off : Addr) (instruction : Instr) (value : Bool)
    (sourcePC : source.machine.pc = base+BitVec.ofNat 64 (4*index))
    (targetPC : target.machine.pc = base+BitVec.ofNat 64 (4*point index))
    (offset : branchOffset (Certificate.source index) = some off)
    (chosen : selected index = some instruction)
    (newOffset : branchOffset instruction = some (displacement index off))
    (left : predicate (Certificate.source index) source.machine = some value)
    (right : predicate instruction target.machine = some value) :
    (Word.exec (Certificate.source index) source).machine.pc =
      base+BitVec.ofNat 64 (4*(if value then (BitVec.ofNat 64 (4*index)+off).toNat/4 else index+1)) ∧
    (Word.exec instruction target).machine.pc =
      base+BitVec.ofNat 64 (4*point (if value then (BitVec.ofNat 64 (4*index)+off).toNat/4 else index+1)) := by
  have shape := conditional_shape index bound off offset
  have leftPC := predicate_pc (Certificate.source index) source.machine off value offset left
  have rightPC := predicate_pc instruction target.machine (displacement index off) value newOffset right
  change (Arm64.exec _ source.machine).pc = _ ∧ (Arm64.exec _ target.machine).pc = _
  rw [leftPC,rightPC,sourcePC,targetPC]
  cases value with
  | false =>
    simp only [Bool.false_eq_true,↓reduceIte]
    exact ⟨by bv_omega,sequential_target base index bound (selected_kept index instruction chosen)⟩
  | true =>
    simp only [↓reduceIte]
    exact ⟨source_destination base index off shape,relative_pc base index off shape⟩

theorem guard_step (first second : Option Symbolic.Guard) (values after : Symbolic.Pair)
    (checked : (first.bind fun left => second.bind fun right => if left = right then some values else none) = some after) :
    ∃ guard, first = some guard ∧ second = some guard ∧ after = values := by
  cases first with
  | none => contradiction
  | some left =>
    cases second with
    | none => contradiction
    | some right =>
      change (if left = right then some values else none) = some after at checked
      split at checked
      · rename_i same
        cases same
        exact ⟨left,rfl,rfl,(Option.some.inj checked).symm⟩
      · contradiction

end STune.Split.Control
