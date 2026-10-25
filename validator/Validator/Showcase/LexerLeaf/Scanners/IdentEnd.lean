import Validator.Showcase.LexerLeaf.Scanners.IdentLoop

/-!
[inferred] The complete frozen identifier summary, including word-byte progress.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — universal helper summary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def identInitEnv (start limit : Nat) : Env :=
  [("i@857",u64 start),("$initializer0",u64 start),("start@811",u64 start),("limit@824",u64 limit)]

 theorem ident_init_exec (a : EntryInput) (m : Mem) (start limit : Nat) :
    identExec a m [("start@811",u64 start),("limit@824",u64 limit)] identInitCode =
      .ok (identInitEnv start limit,.normal) := rfl

 theorem ident_end (a : EntryInput) : ident_end_contract a := by
  intro before start limit fn hfn
  have lookup : lexerS3.function "ident_end" = .ok LaserFragment.fn_945 := rfl
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,source,hstart,hlimit,inputs⟩
  have live : Live c := by
    refine ⟨fun b hb => (ready.2.2.2.2.1 b hb).1,ready.2.2.2.2.2.2.2.2.1,?_,?_⟩
    · rw [ready.1]; decide
    · intro caller hc
      have bound := ready.2.2.2.2.2.2.2.2.2 caller hc
      exact Nat.lt_trans (by decide) bound
  let initBase := {c with todo := .stmt (.seq identLoopCode identAfterCode) :: c.todo}
  obtain ⟨middle,hinit,hframe,heffect,hagree,_⟩ := ident_exec_sound initBase ready.2.2.1 ready.2.2.2.1 source live
    (agrees_of_inputs inputs) (ident_init_exec a c.state.mem start limit)
  have middleFacts : IdentFrame a start limit middle start := by
    refine ⟨source_of_alloc source hframe heffect,by simpa only [hframe] using ready.2.2.1,
      by simpa only [CellDistinct,hframe] using ready.2.2.2.1,
      live.of_alloc hframe (checked_callers (c := initBase) hinit) heffect,?_⟩
    intro pair hp
    simp only [identEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with rfl | rfl | rfl
    · exact hagree _ _ rfl
    · exact hagree _ _ rfl
    · exact hagree _ _ rfl
  let loopBase := {middle with todo := .stmt identAfterCode :: c.todo}
  obtain ⟨last,result,hloop,hframe',heffect',lastFacts,hlo,hhi,stop⟩ :=
    ident_loop loopBase middleFacts hstart hlimit
  let final := {last with todo := .stmt identAfterCode :: c.todo}
  have hreturn : Checked lexerS3 a identAfterCode {last with todo := c.todo} .returned [u64 result] final := by
    change Checked lexerS3 a (.ret [.local "i@857"]) {last with todo := c.todo}
      .returned [u64 result] {last with todo := .stmt (.ret [.local "i@857"]) :: c.todo}
    apply checked_return
    simp only [FragmentV1.evalList,FragmentV1.eval,ident_input_cursor lastFacts.inputs,Bind.bind,Except.bind]
    rfl
  have hbody : Checked lexerS3 a LaserFragment.fn_945.body c .returned [u64 result] final := by
    rw [ident_code]
    exact checked_seq hinit (checked_seq hloop hreturn)
  have hfinalFrame : final.frame = c.frame := hframe'.trans hframe
  have hfinalEffect : AllocReadEffect ["start@811","limit@824"] c.frame c.state final.state :=
    heffect.trans (by simpa only [loopBase,initBase,hframe] using heffect')
  have progress : start < limit → wordByte (byteAt a c.state.mem start) = true → start < result := by
    intro gap word
    have stop' : identAdmit a c.state.mem result limit = false := by
      simpa only [loopBase,heffect.memory] using stop
    by_cases same : result = start
    · rw [same] at stop'
      simp [identAdmit,gap,word] at stop'
    · omega
  exact ⟨.returned,[u64 result],final,hbody,⟨result,rfl,hlo,hhi,progress⟩,
    effect_of_alloc_read ready hfinalFrame (segment_callers hbody.segment) hfinalEffect⟩

#print axioms ident_end
end Validator.Showcase.FragmentV1.Lexer.Scanners
