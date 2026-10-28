import S6.LexSpans.IRContinuationCalls
import S6.LexSpans.IRBody

/-!
[inferred] Finite body prefixes lift to the actual root continuation without
executing it. The safety trace and every shared bit are unchanged.
-- @ref LLP 0002.003.001#8-the-s6-pilot — capture the actual joint return with arbitrary pending tasks.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {c t : Config}

@[simp] theorem appendRoot_state : (appendRoot extra c).state = c.state := by cases h : c.callers <;> simp only [appendRoot,h]
@[simp] theorem appendRoot_frame : (appendRoot extra c).frame = c.frame := by cases h : c.callers <;> simp only [appendRoot,h]

theorem step_appendRoot (next : step p c = .next t) :
    step p (appendRoot extra c) = .next (appendRoot extra t) := by
  by_cases transfer : Lower.FragmentV1.Simulation.FrameTransfer c
  · cases Lower.FragmentV1.Simulation.Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest pending prepared => exact call_appendRoot pending prepared
    | returned expressions values rest pending evaluated returned => exact return_step_appendRoot pending evaluated returned
    | implicit empty void returned => exact implicit_appendRoot empty void returned
  · obtain ⟨same,transported⟩ := ordinary_step_callers (callers := appendLast extra c.callers) transfer next
    cases scope : c.callers with
    | nil => simpa only [appendRoot,scope,same] using ordinary_append (extra := extra) transfer next
    | cons first rest => simpa only [appendRoot,scope,same] using transported

theorem steps_appendRoot (steps : Steps p count c t) :
    Steps p count (appendRoot extra c) (appendRoot extra t) := by
  induction steps with
  | refl => exact .refl _
  | cons next suffix ih => exact .cons (step_appendRoot next) ih

theorem safe_appendRoot (steps : Steps p count c t) (safe : AccessSafe p a count c) :
    AccessSafe p a count (appendRoot extra c) := by
  induction steps with
  | refl => trivial
  | @cons before middle count final next suffix ih =>
    have parts : SafeTransition p a before.state middle.state ∧ AccessSafe p a count middle := by simpa only [AccessSafe,next] using safe
    simpa only [AccessSafe,step_appendRoot next,appendRoot_state] using And.intro parts.1 (ih parts.2)

theorem checked_append_root (callers : c.callers = [])
    (checked : Checked p a stmt {c with todo := []} .returned values t) :
    Checked p a stmt c .returned values (appendRoot c.todo t) := by
  obtain ⟨count,segment,safe,immutable⟩ := checked
  cases segment with
  | returned path pending scope evaluated =>
    rename_i rest exprs
    have scope : t.callers = [] := scope.trans callers
    have path' : Steps p count {c with todo := .stmt stmt::c.todo} (appendRoot c.todo t) := by
      simpa only [appendRoot,callers,scope,List.cons_append,List.nil_append] using steps_appendRoot (extra := c.todo) path
    have safe' : AccessSafe p a count {c with todo := .stmt stmt::c.todo} := by
      simpa only [appendRoot,callers,List.cons_append,List.nil_append] using safe_appendRoot (extra := c.todo) path safe
    refine ⟨count,.returned (es := exprs) (rest := rest++c.todo) path' ?_ ?_ ?_,safe',?_⟩
    · exact show (appendRoot c.todo t).todo = .stmt (.ret exprs) :: (rest++c.todo) by
        simp only [appendRoot,scope,pending,List.cons_append]
    · simp only [appendRoot,scope,callers]
    · simpa only [appendRoot,scope] using evaluated
    · simpa only [appendRoot,scope] using immutable

theorem lex_spans_ir (ready : FrameReady lexSpansFn c) (entry : LexSpansEntry a c source) :
    ∃ (values : List Value) (t : Config),
      Checked lexerS3 a lexSpansFn.body c .returned values t ∧
      t.frame = c.frame ∧ t.callers = c.callers := by
  obtain ⟨buffers,inputs,_⟩ := entry
  obtain ⟨_,state,count,consumed,t,checked,frame,callers,_⟩ := ir_root_body ready buffers inputs
  have empty := root_frame_callers ready
  refine ⟨_,appendRoot c.todo t,checked_append_root empty checked,?_,?_⟩
  · simpa only [appendRoot_frame] using frame
  · simp only [appendRoot,callers,empty]

#print axioms step_appendRoot
#print axioms lex_spans_ir
end S6.LexSpans
