import S6.LexSpans.ResultSource

/-!
[inferred] The frozen final scalar program captures its return without
executing the caller continuation. Source and IR still share every heap bit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual paired LexOut return capture.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem return_source_joint (view : OutputView a c scope state count consumed) (todo : c.todo=[.stmt returnSetup]) :
    ∃ t, Path a c t ∧
      (∃ expressions rest,t.todo=.stmt (.ret expressions)::rest ∧
        evalList t.frame t.state expressions = .ok [u64 (Observation.visibleCount state),u64 state.nref,u64 consumed]) ∧
      Joint.Entry.heap t scope := by
  have inputs : Inputs c (Observation.env state consumed) := by
    intro nv member
    simp only [Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact view.ir.2.2.2.2.1 _ (by simp [LexState.values])
    · exact view.ir.2.2.2.2.1 _ (by simp [LexState.values])
    · exact view.irConsumed _ (by simp)
  let base := {c with todo := []}
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a returnSetup base
    view.ir.2.1.shape view.ir.2.1.distinct (agrees_of_inputs inputs) (Symbolic.noLengths_sound c.frame c.state)
    (Observation.setup_exec state consumed (by have := view.ir.2.2.2.1.2.1; omega))
  have callers : t.callers=c.callers := by cases checked.segment <;> assumption
  have fullEffect : Effect lexSpansFn c t (rootWrites a) :=
    (effect_of_local view.ir.2.1 frame callers (effect.restrict (by simp [lexSpansFn,LaserFragment.fn_935,paramNames,Observation.keep]))).weaken (fun _ no => no.elim)
  have start : {c with todo := [.stmt returnSetup]}=c := Split.restore_todo todo
  have path : Path a c t := by
    refine ⟨checked.count,?_,?_,checked.immutable,fullEffect⟩
    · simpa only [base,start] using checked.segment.path
    · simpa only [base,start] using checked.safe
  have heap : Joint.Entry.heap t scope := ⟨effect.2.1.trans view.heap.1,effect.2.2.1.trans view.heap.2⟩
  cases checked.segment with
  | returned steps pending same values => exact ⟨t,path,⟨_,_,pending,values⟩,heap⟩

#print axioms return_source_joint
end S6.LexSpans
