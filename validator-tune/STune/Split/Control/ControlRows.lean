import STune.Split.Control.RowFrame
import STune.Split.Control.ScalarOps
import STune.Split.Control.PCAlgebra

/-!
[inferred] Calls update only the link origin and PC. Conditional branches
and returns retain every data meaning; branch selection is proved separately.
-- @ref LLP 0002.003#34-producers — give actual control instructions their local semantic rows.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem branch_data (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (link : Bool) (off : Addr) (index : Nat) (holds : DataHolds values environment state) :
    DataHolds (if link then update values 30 (atom 8 index 30) else values) environment (Arm64.exec (.branch link off) state) := by
  intro q valid
  rw [branch_data_view state link off q valid]
  cases link <;> simpa only [Bool.false_eq_true,↓reduceIte,update,valid.2] using holds q valid

theorem call_link (state : Arm64.State) (off : Addr) :
    (Arm64.exec (.branch true off) state).x 30 = state.pc+4 := by
  simp only [Arm64.exec,↓reduceIte,Arm64.State.writeX,show (30 : Reg).toNat < 31 by decide,↓reduceDIte]
  rfl

theorem row_branch (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (link : Bool) (off : Addr)
    (actual : Certificate.source cursor.index = .branch link off) (after : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.before = some after) :
    CoreResult run cursor.index source target invariant.meaning.environment after := by
  have chosen := selected_branch cursor.index cursor.bounds.2.2 link off actual
  have result : after = ⟨if link then update cursor.before.source 30 (atom 8 cursor.index 30) else cursor.before.source,
      if link then update cursor.before.target 30 (atom 8 cursor.index 30) else cursor.before.target⟩ := by
    unfold Symbolic.step at checked
    rw [actual,chosen] at checked
    cases link <;> exact (Option.some.inj checked).symm
  cases result
  refine ⟨?_,?_,?_⟩
  · apply no_stores_heap run cursor.index cursor.bounds.2.2 source target invariant.heap
    · rw [actual]; rfl
    · intro instruction found
      have equal := Option.some.inj (chosen.symm.trans found)
      cases equal
      rfl
    · rw [actual,chosen]
      cases link with
      | false => exact invariant.heap.link
      | true =>
        change ReturnOrigin run
          ((Arm64.exec (.branch true off) source.machine).x 30)
          ((Arm64.exec (.branch true (displacement cursor.index off)) target.machine).x 30)
        rw [call_link,call_link]
        refine Or.inr ⟨cursor.index,cursor.bounds.2.2,⟨off,actual⟩,?_,?_⟩
        · rw [invariant.pcs.1]
          bv_omega
        · rw [invariant.pcs.2]
          exact sequential_target run.a.imageBase cursor.index cursor.bounds.2.2 (selected_kept cursor.index _ chosen)
  · rw [actual]
    exact branch_data cursor.before.source invariant.meaning.environment source.machine link off cursor.index invariant.meaning.sourceData
  · rw [chosen]
    exact branch_data cursor.before.target invariant.meaning.environment target.machine link (displacement cursor.index off) cursor.index invariant.meaning.targetData

theorem conditional_replay (index : Nat) (values after : Symbolic.Pair) (off : Addr)
    (offset : branchOffset (Certificate.source index) = some off) (instruction : Instr)
    (chosen : selected index = some instruction) (checked : Symbolic.step index values = some after) :
    ∃ guard, Symbolic.guard (Certificate.source index) values.source = some guard ∧
      Symbolic.guard instruction values.target = some guard ∧ after = values := by
  have equation : ((Symbolic.guard (Certificate.source index) values.source).bind fun first =>
      (Symbolic.guard instruction values.target).bind fun second => if first = second then some values else none) = some after := by
    unfold Symbolic.step at checked
    generalize actual : Certificate.source index = old at offset checked ⊢
    cases old <;> simp only [branchOffset] at offset
    all_goals first | contradiction | cases offset
    all_goals simpa only [chosen,Bind.bind,Option.bind] using checked
  exact guard_step _ _ values after equation

theorem conditional_no_stores (instruction : Instr) (off : Addr) (offset : branchOffset instruction = some off)
    (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> simp only [branchOffset] at offset <;> first | contradiction | rfl

theorem conditional_link (instruction : Instr) (off : Addr) (offset : branchOffset instruction = some off)
    (state : Arm64.State) : (Arm64.exec instruction state).x 30 = state.x 30 := by
  cases instruction <;> simp only [branchOffset] at offset <;> first | contradiction | rfl

theorem conditional_data (instruction : Instr) (off : Addr) (offset : branchOffset instruction = some off)
    (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (holds : DataHolds values environment state) : DataHolds values environment (Arm64.exec instruction state) := by
  cases instruction <;> simp only [branchOffset] at offset <;> first | contradiction | exact holds

theorem row_conditional (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (off : Addr)
    (offset : branchOffset (Certificate.source cursor.index) = some off) (after : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.before = some after) :
    CoreResult run cursor.index source target invariant.meaning.environment after := by
  obtain ⟨instruction,chosen,newOffset⟩ := conditional_selected cursor.index cursor.bounds.2.2 off offset
  obtain ⟨_guard,_left,_right,result⟩ := conditional_replay cursor.index cursor.before after off offset instruction chosen checked
  cases result
  refine ⟨?_,conditional_data _ off offset _ _ source.machine invariant.meaning.sourceData,?_⟩
  · apply no_stores_heap run cursor.index cursor.bounds.2.2 source target invariant.heap
      (conditional_no_stores _ off offset source.machine)
    · intro candidate found
      have equal := Option.some.inj (chosen.symm.trans found)
      cases equal
      exact conditional_no_stores _ _ newOffset target.machine
    · rw [chosen]
      change ReturnOrigin run ((Arm64.exec (Certificate.source cursor.index) source.machine).x 30)
        ((Arm64.exec instruction target.machine).x 30)
      rw [conditional_link _ off offset,conditional_link _ _ newOffset]
      exact invariant.heap.link
  · rw [chosen]
    exact conditional_data _ _ newOffset _ _ target.machine invariant.meaning.targetData

theorem row_return (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target)
    (actual : Certificate.source cursor.index = .branchReg 30 true) (after : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.before = some after) :
    CoreResult run cursor.index source target invariant.meaning.environment after := by
  have chosen := selected_return cursor.index cursor.bounds.2.2 actual
  have result : after = cursor.before := by
    unfold Symbolic.step at checked
    rw [actual,chosen] at checked
    exact (Option.some.inj checked).symm
  cases result
  refine ⟨?_,?_,?_⟩
  · apply no_stores_heap run cursor.index cursor.bounds.2.2 source target invariant.heap
    · rw [actual]; rfl
    · intro candidate found
      have equal := Option.some.inj (chosen.symm.trans found)
      cases equal
      rfl
    · rw [actual,chosen]
      exact invariant.heap.link
  · rw [actual]
    exact invariant.meaning.sourceData
  · rw [chosen]
    exact invariant.meaning.targetData

end STune.Split.Control
