import S6.LexSpans.Schema.Observe
import S6.ScanLine.Closed
import S6.ScanLine.IntegerResult
import Validator.Showcase.LexerCore.Composition

/-!
[inferred] Apply the closed scan joint at the actual callee entry and identify
its captured pending return with S3's specification. Generic schema preservation
recovers typed State field lookup for subsequent real root calls.
-- @ref LLP 0002.003.001#8-the-s6-pilot — scan_line observation and actual record copy-out.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem scan_result_shape : ResultShape.BodyShape (.integer .u32) scanLine.body := by
  unfold scanLine
  simp only [ResultShape.BodyShape,ResultShape.StmtShape]
  repeat' constructor

theorem scan_callee_spec (normal : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (a : EntryInput) (c : Config) (entry : Scope) (initial : LexState) (start finish available : Nat)
    (ready : FrameReady scanLineFn c) (scan : ScanReady a c initial start finish available)
    (input : Inputs c (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (contract : ScanLineEntry a c entry) (contextOK : Schema.ContextOK entry.context) :
    ∃ (code : Nat) (t : Config) (final : Scope),
      Checked lexerS3 a scanLineFn.body c .returned [u32 code] {t with callers := c.callers} ∧
      t.frame = c.frame ∧ t.callers = stoppedCallers c.callers ∧
      BodyPath fullLayouts fullProgram scanLine.body entry (.returned (Val.nat .u32 code)) final ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧
      ScanReturned a {c with callers := stoppedCallers c.callers} initial start finish available [u32 code] t ∧
      Schema.ContextOK final.context ∧
      ∀ current cursor bad,
        Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor),("bad_col@1360",u32 bad)]) →
        FieldsAgree final.context current := by
  let guarded := {c with callers := stoppedCallers c.callers}
  have specification : ∃ values t, Checked lexerS3 a scanLineFn.body guarded .returned values t ∧
      ScanReturned a guarded initial start finish available values t := by
    obtain ⟨mode,values,t,count,segment,result,safe,immutable⟩ :=
      scan_line_summary a (helper_summaries a) guarded initial start finish available scanLineFn rfl guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,scan,input⟩
    cases mode <;> simp only [Posts.at,returns] at result
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,result⟩
  have guardContract : ScanLineEntry a guarded entry := contract
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returned,shared,post⟩ :=
    normal_with_spec normal ready guardContract specification
  have postCopy := post
  obtain ⟨current,cursor,bad,code,rfl,rest⟩ := postCopy
  have sourceBody : BodyPath fullLayouts fullProgram scanLine.body entry (.returned result) final := body
  have resultEq := u32_result_value scan_result_shape sourceBody returned
  subst result
  have finalContext := Schema.context_after_body contextOK (show Schema.bodyOK scanLine.body = true by cbv) sourceBody
  refine ⟨code,t,final,checked,frame,callers,sourceBody,shared,post,finalContext,?_⟩
  intro state cursor bad inputs
  apply Schema.state_from_inouts finalContext shared.2.2
  intro name value member
  rw [←frame]
  exact inputs _ (List.mem_append_left _ member)

#print axioms scan_callee_spec
end S6.LexSpans
