import STune.Split.Control.RowMemory
import STune.Split.Control.ADRRows
import STune.Split.Control.ScalarRows

/-!
[inferred] Dispatch every checked source instruction to actual data, memory
and control semantics. No tune row is assumed by another row case.
-- @ref LLP 0002.003#34-producers — lift the complete literal recipe family to actual execution.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem row_step (calls : ∀ index, index < 6027 → ∀ off, Certificate.source index = .branch true off → index ∈ controlLive.calls)
    (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (rest : List Instr)
    (history : History run (Certificate.source cursor.index::rest) source)
    (safe : ∀ event ∈ Lower.accesses (Certificate.source cursor.index) source.machine, AccessAllowed source event)
    (flow : flowCheck cursor.index = true) (extra : replayBranchRow cursor.index cursor.before = true)
    (after : Symbolic.Pair) (checked : Symbolic.step cursor.index cursor.before = some after) :
    CoreResult run cursor.index source target invariant.meaning.environment after ∧
      Outcome run cursor.index (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target) := by
  have form : semanticForm (Certificate.source cursor.index) (selected cursor.index) = true := (Bool.and_eq_true_iff.mp flow).2
  have formCopy := form
  generalize actual : Certificate.source cursor.index = instruction at formCopy
  cases instruction with
  | branch link off =>
    rw [←actual]
    exact ⟨row_branch run cursor source target invariant link off actual after checked,
      Or.inl (branch_route run cursor source target invariant link off actual)⟩
  | branchCond condition off =>
    rw [←actual]
    have offset : branchOffset (Certificate.source cursor.index) = some off := by rw [actual]; rfl
    exact ⟨row_conditional run cursor source target invariant off offset after checked,
      Or.inl (conditional_route run cursor source target invariant off offset form extra after checked)⟩
  | compareBranch width nonzero register off =>
    rw [←actual]
    have offset : branchOffset (Certificate.source cursor.index) = some off := by rw [actual]; rfl
    exact ⟨row_conditional run cursor source target invariant off offset after checked,
      Or.inl (conditional_route run cursor source target invariant off offset form extra after checked)⟩
  | testBranch nonzero register bit off =>
    rw [←actual]
    have offset : branchOffset (Certificate.source cursor.index) = some off := by rw [actual]; rfl
    exact ⟨row_conditional run cursor source target invariant off offset after checked,
      Or.inl (conditional_route run cursor source target invariant off offset form extra after checked)⟩
  | branchReg register returned =>
    rw [←actual]
    have shape := row_shape cursor.index cursor.bounds.2.2
    unfold rowShape at shape
    rw [actual] at shape
    have shape : register = 30 ∧ returned = true := of_decide_eq_true (Bool.and_eq_true_iff.mp shape).2
    rcases shape with ⟨rfl,rfl⟩
    exact ⟨row_return run cursor source target invariant actual after checked,return_route calls run cursor source target invariant actual⟩
  | memory load size rt rn mode =>
    rw [←actual]
    refine ⟨row_memory run cursor source target invariant rest history safe form load size rt rn mode actual after checked,
      Or.inl (sequential_route run cursor source target invariant flow (by rw [actual]; rfl) ?_)⟩
    intro candidate chosen
    obtain ⟨off,modeEq⟩ := source_offset cursor.index cursor.bounds.2.2 load size rt rn mode actual
    rw [modeEq] at actual
    obtain ⟨dst,base,addr,rfl,_plain⟩ := selected_memory cursor.index cursor.bounds.2.2 load size rt rn off actual candidate chosen
    rfl
  | adr page rd off =>
    rw [←actual]
    cases page with
    | false =>
      refine ⟨row_adr run cursor source target invariant rd off actual form after checked,
        Or.inl (sequential_route run cursor source target invariant flow (by rw [actual]; rfl) ?_)⟩
      intro candidate chosen
      obtain ⟨dst,rfl⟩ := selected_adr cursor.index cursor.bounds.2.2 rd off actual candidate chosen
      rfl
    | true =>
      simp only [Symbolic.step,actual,Symbolic.scalar,SClean.Scalar.compile,Bind.bind,Option.bind] at checked
      contradiction
  | _ =>
    rw [←actual]
    first
    | exact row_scalar_step run cursor source target invariant flow (by rw [actual]; rfl) after checked
    | simp only [Symbolic.step,actual,Symbolic.scalar,SClean.Scalar.compile,Bind.bind,Option.bind] at checked
      contradiction

end STune.Split.Control
