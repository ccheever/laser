import STune.Split.Control.RowScalar
import STune.Split.Control.Routes

/-!
[inferred] Successful scalar compilation supplies both actual data replay
and the fallthrough control transition, including erased target instructions.
-- @ref LLP 0002.003#34-producers — compose scalar semantics with the checked PC map.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem scalar_pair_checked (index : Nat) (values after : Symbolic.Pair)
    (supported : SPromote.PureSound.supported (Certificate.source index) = true)
    (checked : Symbolic.step index values = some after) :
    ((Symbolic.scalar (Certificate.source index) values.source).bind fun left =>
      (optionalScalar (selected index) values.target).bind fun right => some (Symbolic.Pair.mk left right)) = some after := by
  unfold Symbolic.step at checked
  generalize actual : Certificate.source index = instruction at supported checked ⊢
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported
  all_goals first | contradiction | skip
  all_goals
    cases chosen : selected index <;> simpa only [optionalScalar,chosen,Bind.bind,Option.bind,Pure.pure] using checked

theorem scalar_forms (instruction : Instr) (selected : Option Instr)
    (supported : SPromote.PureSound.supported instruction = true)
    (checked : semanticForm instruction selected = true) :
    dataScalar instruction = true ∧ selected.toList.all dataScalar = true := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first
    | contradiction
    | exact Bool.and_eq_true_iff.mp checked

theorem row_scalar_step (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (flow : flowCheck cursor.index = true)
    (supported : SPromote.PureSound.supported (Certificate.source cursor.index) = true)
    (after : Symbolic.Pair) (checked : Symbolic.step cursor.index cursor.before = some after) :
    CoreResult run cursor.index source target invariant.meaning.environment after ∧
      Outcome run cursor.index (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target) := by
  have paired := scalar_pair_checked cursor.index cursor.before after supported checked
  have form : semanticForm (Certificate.source cursor.index) (selected cursor.index) = true := (Bool.and_eq_true_iff.mp flow).2
  have forms := scalar_forms _ _ supported form
  have result := row_scalar run cursor.index cursor.bounds.2.2 source target invariant.heap cursor.before after invariant.meaning.environment
    invariant.meaning.sourceData invariant.meaning.targetData forms.1 forms.2 paired
  obtain ⟨_left,_sourceChecked,remaining⟩ := Option.bind_eq_some_iff.mp paired
  obtain ⟨right,targetChecked,_output⟩ := Option.bind_eq_some_iff.mp remaining
  refine ⟨result,Or.inl (sequential_route run cursor source target invariant flow (scalar_sequential _ supported) ?_)⟩
  intro instruction chosen
  have compiled : Symbolic.scalar instruction cursor.before.target = some right := by
    simpa only [optionalScalar,chosen] using targetChecked
  exact scalar_sequential instruction (scalar_supported instruction _ _ compiled)

end STune.Split.Control
