import STune.Split.Control.ControlRows
import STune.Split.Control.FlowChecks

/-!
[inferred] Every actual source row transfers to a checked source coordinate
or the host. Return edges are selected from related real saved-link values.
-- @ref LLP 0002.003#34-producers — route the actual execution rather than the symbolic call summary.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

def Routed (run : Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop :=
  ∃ next, next ∈ realNext index ∧ PCs run next source target

def Outcome (run : Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop :=
  Routed run index source target ∨ Finished run source target

theorem sequential_next (index : Nat) (sequential : Recipe.sequential (Certificate.source index) = true) :
    realNext index = (if index+1 < 6027 then [index+1] else []) := by
  unfold realNext
  generalize actual : Certificate.source index = instruction at sequential ⊢
  cases instruction <;> simp only [Recipe.sequential] at sequential <;> first | contradiction | rfl

theorem flow_sequential_bound (index : Nat) (checked : flowCheck index = true)
    (sequential : Recipe.sequential (Certificate.source index) = true) : index+1 < 6027 := by
  unfold flowCheck at checked
  simp only [Bool.and_eq_true] at checked
  have bounded := checked.1.2
  generalize actual : Certificate.source index = instruction at sequential bounded
  cases instruction <;> simp only [Recipe.sequential] at sequential <;> first | contradiction | exact of_decide_eq_true bounded

theorem sequential_route (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (flow : flowCheck cursor.index = true)
    (left : Recipe.sequential (Certificate.source cursor.index) = true)
    (right : ∀ instruction, selected cursor.index = some instruction → Recipe.sequential instruction = true) :
    Routed run cursor.index (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target) := by
  have bound := flow_sequential_bound cursor.index flow left
  refine ⟨cursor.index+1,?_,?_,?_⟩
  · rw [sequential_next cursor.index left,if_pos bound]
    exact List.mem_singleton_self _
  · change (Arm64.exec (Certificate.source cursor.index) source.machine).pc = _
    rw [Recipe.sequential_pc _ source.machine left,invariant.pcs.1]
    bv_omega
  · cases chosen : selected cursor.index with
    | none =>
      change target.machine.pc = _
      rw [invariant.pcs.2]
      exact deleted_target run.a.imageBase cursor.index cursor.bounds.2.2 (selected_removed cursor.index chosen)
    | some instruction =>
      change (Arm64.exec instruction target.machine).pc = _
      rw [Recipe.sequential_pc instruction target.machine (right instruction chosen),invariant.pcs.2]
      exact sequential_target run.a.imageBase cursor.index cursor.bounds.2.2 (selected_kept cursor.index instruction chosen)

theorem branch_route (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (link : Bool) (off : Addr)
    (actual : Certificate.source cursor.index = .branch link off) :
    Routed run cursor.index (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target) := by
  have chosen := selected_branch cursor.index cursor.bounds.2.2 link off actual
  have checked := row_shape cursor.index cursor.bounds.2.2
  unfold rowShape at checked
  rw [actual] at checked
  have shape : destinationShape cursor.index off = true := (Bool.and_eq_true_iff.mp checked).2
  let next := (BitVec.ofNat 64 (4*cursor.index)+off).toNat/4
  refine ⟨next,?_,?_,?_⟩
  · unfold realNext
    rw [actual]
    cases link <;> exact List.mem_singleton_self _
  · rw [actual]
    change source.machine.pc+off = _
    rw [invariant.pcs.1]
    exact source_destination run.a.imageBase cursor.index off shape
  · rw [chosen]
    change target.machine.pc+displacement cursor.index off = _
    rw [invariant.pcs.2]
    exact relative_pc run.a.imageBase cursor.index off shape

theorem conditional_next (index : Nat) (off : Addr)
    (offset : branchOffset (Certificate.source index) = some off) :
    realNext index = [index+1,(BitVec.ofNat 64 (4*index)+off).toNat/4] := by
  unfold realNext
  generalize actual : Certificate.source index = instruction at offset ⊢
  cases instruction <;> simp only [branchOffset] at offset <;> first | contradiction | cases offset; rfl

theorem conditional_forms (instruction : Instr) (off : Addr) (offset : branchOffset instruction = some off)
    (candidate : Instr) (checked : semanticForm instruction (some candidate) = true) :
    predicateData instruction ∧ predicateData candidate := by
  cases instruction <;> simp only [branchOffset] at offset
  all_goals first | contradiction | cases offset
  all_goals
    simpa only [semanticForm,Option.toList_some,List.all_cons,List.all_nil,Bool.and_true,Bool.and_eq_true,decide_eq_true_eq] using checked

theorem conditional_route (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (off : Addr)
    (offset : branchOffset (Certificate.source cursor.index) = some off)
    (form : semanticForm (Certificate.source cursor.index) (selected cursor.index) = true)
    (extra : replayBranchRow cursor.index cursor.before = true)
    (after : Symbolic.Pair) (checked : Symbolic.step cursor.index cursor.before = some after) :
    Routed run cursor.index (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target) := by
  obtain ⟨instruction,chosen,newOffset⟩ := conditional_selected cursor.index cursor.bounds.2.2 off offset
  obtain ⟨guard,leftFound,rightFound,_result⟩ := conditional_replay cursor.index cursor.before after off offset instruction chosen checked
  have forms := form
  rw [chosen] at forms
  have ordinary := conditional_forms _ off offset instruction forms
  have extras := Bool.and_eq_true_iff.mp extra
  have rightBoolean := List.all_eq_true.mp extras.2 instruction (by rw [chosen]; exact List.mem_singleton_self _)
  have left := guard_sound_data_local _ cursor.before.source invariant.meaning.environment source.machine invariant.meaning.sourceData ordinary.1
    (branch_boolean_sound _ _ extras.1) guard leftFound
  have right := guard_sound_data_local instruction cursor.before.target invariant.meaning.environment target.machine invariant.meaning.targetData ordinary.2
    (branch_boolean_sound instruction _ rightBoolean) guard rightFound
  have pcs := conditional_pcs run.a.imageBase cursor.index cursor.bounds.2.2 source target off instruction
    (guardValue invariant.meaning.environment guard) invariant.pcs.1 invariant.pcs.2 offset chosen newOffset left right
  refine ⟨_,?_,pcs.1,?_⟩
  · rw [conditional_next cursor.index off offset]
    cases guardValue invariant.meaning.environment guard <;> simp
  · rw [chosen]
    exact pcs.2

theorem return_pc (state : Arm64.State) : (Arm64.exec (.branchReg 30 true) state).pc = state.x 30 := by
  simp only [Arm64.exec,Arm64.State.readX,show (30 : Reg).toNat < 31 by decide,↓reduceDIte]
  rfl

theorem return_route (calls : ∀ index, index < 6027 → ∀ off, Certificate.source index = .branch true off → index ∈ controlLive.calls)
    (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target)
    (actual : Certificate.source cursor.index = .branchReg 30 true) :
    Outcome run cursor.index (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target) := by
  have chosen := selected_return cursor.index cursor.bounds.2.2 actual
  rcases invariant.heap.link with ⟨left,right⟩ | ⟨call,bound,⟨off,callFound⟩,left,right⟩
  · right
    rw [actual,chosen]
    constructor
    · change (Arm64.exec (.branchReg 30 true) source.machine).pc = _
      rw [return_pc]
      exact left
    · change (Arm64.exec (.branchReg 30 true) target.machine).pc = _
      rw [return_pc]
      exact right
  · left
    refine ⟨call+1,?_,?_,?_⟩
    · unfold realNext
      rw [actual]
      exact List.mem_map.mpr ⟨call,calls call bound off callFound,rfl⟩
    · rw [actual]
      change (Arm64.exec (.branchReg 30 true) source.machine).pc = _
      rw [return_pc]
      exact left
    · rw [chosen]
      change (Arm64.exec (.branchReg 30 true) target.machine).pc = _
      rw [return_pc]
      exact right

end STune.Split.Control
