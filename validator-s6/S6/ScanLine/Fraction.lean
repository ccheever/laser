import S6.ScanLine.NumberValues
import Validator.Showcase.LexerCore.ScanDecimal.Mantissa

/-!
[inferred] Optional fractional syntax composes the shared increment and loop.
The existing S3 certificate supplies the same endpoint under the same bytes.
-- @ref LLP 0002.003.001#8-the-s6-pilot — decimal fraction composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

theorem fraction_source (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ final, Prefix fullLayouts fullProgram [fractionStmt] s .normal final ∧
      CursorScope a final (ScanDecimal.fractionEnd a s.context.heap.mem pos finish) finish ∧
      LocalEffect ["i"] s final := by
  have hn := header.view.maxInput
  have test := fraction_test header ordered bound
  by_cases positive : ScanDecimal.fractionOK a s.context.heap.mem pos finish = true
  · have inside : pos+1 < finish := of_decide_eq_true ((ScanDecimal.and_true (ScanDecimal.and_true positive).1).1)
    let middle := put s "i" (Val.nat .size (pos+1))
    have updated : CursorScope a middle (pos+1) finish := header.put_cursor _
    obtain ⟨final,loop,after_,effect,_,_⟩ := digit_loop_source updated (by omega) bound
    have increment : Prefix fullLayouts fullProgram [.addAssign (.local "i") (.num .size 1)] s .normal middle :=
      add_local_size header.cursor header.writeCursor (by change pos+1 ≤ 9007199254740991; omega) (by decide) Prefix.nil
    have body := increment.append loop
    have path : Prefix fullLayouts fullProgram [fractionStmt] s .normal final := by
      rw [fraction_shape]
      exact Prefix.branch (expr_result (other := .bool true) test (by rw [positive])) body
    refine ⟨final,path,?_,(LocalEffect.put (by simp)).trans effect⟩
    simpa only [ScanDecimal.fractionEnd,positive,↓reduceIte,middle,put_heap] using after_
  · have negative := Bool.eq_false_iff.mpr positive
    refine ⟨s,?_,?_,LocalEffect.refl⟩
    · rw [fraction_shape]
      exact Prefix.branch (expr_result (other := .bool false) test (by rw [negative])) Prefix.nil
    · simpa only [ScanDecimal.fractionEnd,negative,Bool.false_eq_true,↓reduceIte] using header

theorem fraction_joint (_callees : Callees) (c : Config) (begin : Nat)
    (src : Source a c) (live : LiveFrame scanLineFn c)
    (inputs : Inputs c (ScanDecimal.numberEnv begin pos finish))
    (header : CursorScope a s pos finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ (t : Config) (final : Scope),
      Checked lexerS3 a ScanDecimal.fraction c .normal [] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ ReadEffect ScanDecimal.numberKeep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram [fractionStmt] s .normal final ∧
      CursorScope a final (ScanDecimal.fractionEnd a c.state.mem pos finish) finish ∧ LocalEffect ["i"] s final ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧
      t.frame.read t.state "i@1393" = .ok (u64 (ScanDecimal.fractionEnd a c.state.mem pos finish)) ∧
      Inputs t [("begin@1610",u64 begin),("end@1289",u64 finish)] := by
  obtain ⟨env,run,cursorRead,endRead,beginRead⟩ :=
    ScanDecimal.fraction_certificate a c.state.mem begin pos finish src.1.1.1 ordered bound
  obtain ⟨t,checked,frame,effect,agree,_⟩ := ScanDecimal.number_exec_sound a c ScanDecimal.fraction _ env
    live.shape live.distinct src (agrees_of_inputs inputs) run
  obtain ⟨final,path,after_,localEffect⟩ := fraction_source header ordered bound
  have endpoint : ScanDecimal.fractionEnd a s.context.heap.mem pos finish =
      ScanDecimal.fractionEnd a c.state.mem pos finish := by rw [shared.1]
  refine ⟨t,final,checked,frame,?_,effect,path,by simpa only [endpoint] using after_,localEffect,?_,agree _ _ cursorRead,?_⟩
  · cases checked.segment <;> assumption
  · exact shared_read_effect (localEffect.shared_scan (by simp) (by simp) shared)
      (restrict_read effect (fun _ member => List.mem_append_left _ member))
  · intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact agree _ _ beginRead
    · exact agree _ _ endRead

#print axioms fraction_joint
end S6.ScanLine
