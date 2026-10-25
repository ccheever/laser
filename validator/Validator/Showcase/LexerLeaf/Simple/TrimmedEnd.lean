import Validator.Showcase.LexerLeaf.Simple.TrimmedLoop

/-!+[inferred] Complete frozen trimmed-end summary, including every backward branch.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — universal helper safety and bounds.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def trimmedInitEnv (begin finish : Nat) : Env :=
  [("end@5014",u64 finish),("$initializer0",u64 finish),
    ("begin@4967",u64 begin),("finish@4980",u64 finish)]

theorem trimmed_init_exec (a : EntryInput) (m : Mem) (begin finish : Nat) :
    trimmedExec a m [("begin@4967",u64 begin),("finish@4980",u64 finish)] trimmedParts.init =
      .ok (trimmedInitEnv begin finish,.normal) := rfl

theorem trimmed_end (a : EntryInput) : trimmed_end_contract a := by
  intro before begin finish fn hfn
  have lookup : lexerS3.function "trimmed_end" = .ok LaserFragment.fn_950 := rfl
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,source,hbegin,hlimit,inputs⟩
  let loop := Stmt.while trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body
  let initBase := { c with todo := .stmt (.seq loop trimmedParts.after) :: c.todo }
  obtain ⟨middle,hinit,hframe,heffect,hagree,_⟩ := trimmed_exec_sound initBase ready.2.2.1 ready.2.2.2.1 source
    (agrees_of_inputs inputs) (trimmed_init_exec a c.state.mem begin finish)
  have middleFacts : TrimmedFrame a begin finish middle finish := by
    refine ⟨source_of_read source hframe heffect,?_,?_,?_⟩
    · simpa only [hframe] using ready.2.2.1
    · simpa only [CellDistinct,hframe,initBase] using ready.2.2.2.1
    · intro pair hp
      simp only [trimmedEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
      rcases hp with rfl | rfl | rfl
      · exact hagree _ _ rfl
      · exact hagree _ _ rfl
      · exact hagree _ _ rfl
  let loopBase := { middle with todo := .stmt trimmedParts.after :: c.todo }
  obtain ⟨last,result,hloop,hframe',heffect',lastFacts,hlo,hhi⟩ :=
    trimmed_loop loopBase middleFacts hbegin (Nat.le_refl finish) hlimit
  let final := { last with todo := .stmt trimmedParts.after :: c.todo }
  have hreturn : Checked lexerS3 a trimmedParts.after {last with todo := c.todo} .returned [u64 result] final := by
    change Checked lexerS3 a (.ret [.local "end@5014"]) {last with todo := c.todo}
      .returned [u64 result] {last with todo := .stmt (.ret [.local "end@5014"]) :: c.todo}
    apply checked_return
    simp only [FragmentV1.evalList,FragmentV1.eval,trimmed_input_cursor lastFacts.2.2.2,
      Bind.bind,Except.bind]
    rfl
  have hbody : Checked lexerS3 a LaserFragment.fn_950.body c .returned [u64 result] final := by
    rw [trimmed_body]
    exact checked_seq hinit (checked_seq hloop hreturn)
  have hfinalFrame : final.frame = c.frame := hframe'.trans hframe
  have hfinalEffect : ReadEffect ["begin@4967","finish@4980"] c.frame c.state final.state :=
    heffect.trans (by simpa only [loopBase,initBase,hframe] using heffect')
  exact ⟨.returned,[u64 result],final,hbody,⟨result,rfl,hlo,hhi⟩,
    effect_of_read ready hfinalFrame (segment_callers hbody.segment) hfinalEffect⟩

#print axioms trimmed_end
end Validator.Showcase.FragmentV1.Lexer.Simple
