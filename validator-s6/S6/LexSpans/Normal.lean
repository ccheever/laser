import S6.LexSpans.OuterJoint
import S6.LexSpans.EofStepJoint
import S6.LexSpans.ReturnJoint
import S6.LexSpans.IRContinuationSteps

/-!
[inferred] The fresh literal, actual-scope outer loop, EOF calls and LexOut
return compose under the frozen root entry. The captured IR prefix is lifted
to arbitrary pending tasks; the source Scope and every heap bit stay unchanged.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete arbitrary-continuation lex_spans refinement.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem lex_spans_normal (helpers : Joint.HelpersReady) (scan : Joint.Normal scanLineFn scanLine ScanLineEntry) :
    Joint.Normal lexSpansFn lexSpans LexSpansEntry := by
  intro a c entry ready contract
  obtain ⟨head,initialPath,header,sourceInitial,previous⟩ := initial_joint ready contract
  have schema := Schema.initial_state_ok (Parameters.of_entry contract)
  obtain ⟨afterLoop,loopScope,state,count,consumed,loopPath,info,loopView,sourceLoop⟩ :=
    outer_loop_source_joint helpers scan header schema previous
  obtain ⟨afterEOF,finalState,finalScope,eofPath,eofView,returnTodo,sourceEOF⟩ := eof_source_joint helpers info loopView
  obtain ⟨returned,returnPath,⟨expressions,rest,pending,evaluated⟩,heap⟩ := return_source_joint eofView returnTodo
  have whole := initialPath.trans (loopPath.trans (eofPath.trans returnPath))
  let values := [u64 (Observation.visibleCount finalState),u64 finalState.nref,u64 consumed]
  have checked : Checked lexerS3 a lexSpansFn.body {c with todo := []} .returned values returned :=
    ⟨whole.count,.returned whole.steps pending whole.effect.2.1 evaluated,whole.safe,whole.immutable⟩
  have empty := root_frame_callers ready
  have returnedEmpty : returned.callers=[] := whole.effect.2.1.trans empty
  have captured : Checked lexerS3 a lexSpansFn.body c .returned values (appendRoot c.todo returned) := checked_append_root empty checked
  have frame : (appendRoot c.todo returned).frame=c.frame := by
    simpa only [appendRoot_frame] using whole.effect.1
  have callers : (appendRoot c.todo returned).callers=c.callers := by
    simp only [appendRoot,returnedEmpty,empty]
  have sourceBody : BodyPath fullLayouts fullProgram lexSpans.body entry (.returned (lexOutValue finalState consumed)) finalScope := by
    rw [root_shape]
    exact sourceInitial _ _ _ (sourceLoop _ _ _ (sourceEOF _ _ _ (result_source_path eofView)))
  have shared : SharedStateAgree lexSpansFn c.frame (appendRoot c.todo returned).state finalScope.context :=
    ⟨by simpa only [appendRoot_state] using heap.1,by simpa only [appendRoot_state] using heap.2,
      by simp [InoutsAgree,lexSpansFn,LaserFragment.fn_935]⟩
  exact ⟨values,appendRoot c.todo returned,lexOutValue finalState consumed,finalScope,captured,frame,callers,sourceBody,
    (by intro impossible; cases impossible),lex_out_return_values,shared⟩

#print axioms lex_spans_normal
end S6.LexSpans
