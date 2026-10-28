import S6.LexSpans.TrimCallee
import S6.ScanLine.ScalarPredicateCall
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationReturn

/-!+[inferred] The supplied declaration joint is applied at its real callee Scope.
Its captured return shares S3's Boolean meaning and read-only footprint.
-- @ref LLP 0002.003.001#8-the-s6-pilot — root declaration call boundary.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem declaration_result_shape : ResultShape.BodyShape .boolean declaration.body := by
  unfold declaration
  simp only [ResultShape.BodyShape,ResultShape.StmtShape]
  repeat' constructor

theorem declaration_callee_spec (helpers : Joint.HelpersReady) (a : EntryInput) (c : Config) (entry : Scope)
    (begin finish : Nat) (ready : FrameReady RootSplit.Snapshot.Declaration.fn c)
    (src : Source a c) (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (inputs : Inputs c [(RootSplit.Snapshot.Declaration.first,u64 begin),(RootSplit.Snapshot.Declaration.last,u64 finish)])
    (contract : Joint.Entry.declaration a {c with callers := stoppedCallers c.callers} entry)
    (heap : Joint.Entry.heap c entry) :
    ∃ (value : Bool) (t : Config) (final : Scope),
      Checked lexerS3 a RootSplit.Snapshot.Declaration.fn.body c .returned [.bool value] {t with callers := c.callers} ∧
      t.frame = c.frame ∧ RootSplit.Snapshot.Declaration.DeclGuarantee a c.state.mem begin finish value ∧
      Effect RootSplit.Snapshot.Declaration.fn c {t with callers := c.callers} (fun _ => False) ∧
      BodyPath fullLayouts fullProgram declaration.body entry (.returned (.bool value)) final ∧
      final.context.heap = entry.context.heap := by
  let guarded := {c with callers := stoppedCallers c.callers}
  have specification : ∃ values t,
      Checked lexerS3 a RootSplit.Snapshot.Declaration.fn.body guarded .returned values t ∧
      (∃ b, values = [.bool b] ∧ RootSplit.Snapshot.Declaration.DeclGuarantee a c.state.mem begin finish b) ∧
        Effect RootSplit.Snapshot.Declaration.fn guarded t (fun _ => False) := by
    obtain ⟨mode,values,t,count,segment,post,safe,immutable⟩ :=
      (helper_summaries a).declaration guarded begin finish RootSplit.Snapshot.Declaration.fn rfl guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,src,ordered,bound,inputs⟩
    cases mode <;> simp only [Posts.at,returns] at post
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,post⟩
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared,post⟩ :=
    normal_with_spec helpers.declarationNormal ready contract specification
  obtain ⟨⟨value,rfl,guarantee⟩,effect⟩ := post
  have sourceBody : BodyPath fullLayouts fullProgram declaration.body entry (.returned result) final := body
  have resultEq := ResultShape.boolean_value declaration_result_shape sourceBody returns
  subst result
  have actualEffect : Effect RootSplit.Snapshot.Declaration.fn c {t with callers := c.callers} (fun _ => False) :=
    ⟨frame,rfl,effect.2.2⟩
  have memory : final.context.heap.mem = entry.context.heap.mem := by
    rw [←shared.1]
    exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans heap.1
  have initialized : final.context.heap.initialized = entry.context.heap.initialized := by
    rw [←shared.2.1]
    exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans heap.2
  exact ⟨value,t,final,checked,frame,guarantee,actualEffect,sourceBody,
    heap_eq (body_heap_private sourceBody) memory initialized⟩

#print axioms declaration_callee_spec
end S6.LexSpans
