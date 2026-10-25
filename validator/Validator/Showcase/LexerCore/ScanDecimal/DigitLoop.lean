import Validator.Showcase.LexerCore.ScanDecimal.LoopFacts

/-!
[inferred] A single rank induction handles the three frozen digit loops.
It retains both the terminal cursor and every admitted digit in the source slice.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finite checked decimal scans.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

local notation "RPath" => Hoare.CoreRules.ReadPath

 theorem digit_loop_head (k : Loop) (a : EntryInput) (finish : Nat) (tail : List Task)
    (hf : finish ≤ a.n) :
    ∀ rank cursor c previous, finish-cursor = rank → Facts a c cursor finish → cursor ≤ finish →
      c.todo = .loopHead (prep k) (cond k) (ann k) (body k) previous :: tail →
      (previous = none ∨ ∃ old, previous = some [old] ∧ finish-cursor < old) →
      ∃ t next, RPath lexerS3 a keep c t ∧ Facts a t next finish ∧
        t.todo = tail ∧ cursor ≤ next ∧ next ≤ finish ∧
        admit a c.state.mem next finish = false ∧
        (∀ j, cursor ≤ j → j < next → digitByte (byteAt a c.state.mem j) = true) := by
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro cursor c previous rankEq facts hc todo decrease
    have hn : a.n ≤ 16777214 := facts.source.1.1.1
    let prepBase := {c with todo := .loopTest (prep k) (cond k) (ann k) (body k) previous :: tail}
    have head := Hoare.CoreRules.step_loopHead (prep := prep k) (cond := cond k)
      (body := body k) (previous := previous) lexerS3 {c with todo := tail}
      (loop_invariants k (facts_todo facts tail) hc hf)
    change step lexerS3 {c with todo := .loopHead (prep k) (cond k) (ann k) (body k) previous :: tail} =
      .next {prepBase with todo := .stmt (prep k) :: prepBase.todo} at head
    rw [Split.restore_todo todo] at head
    have headPath := Hoare.CoreRules.ReadPath.todoStep lexerS3 a keep c head
    obtain ⟨pe,prepExec,flagRead,cursorRead⟩ := prep_certificate k a c.state.mem cursor finish hn hc hf
    obtain ⟨p,prepared,pFrame,pEffect,pAgree,_⟩ := exec_sound a prepBase (prep k)
      (env cursor finish) pe facts.shape facts.distinct facts.source facts.inputs prepExec
    have prefixPath := headPath.trans (Hoare.CoreRules.Checked.readPath prepared pFrame pEffect)
    have pCallers : p.callers = c.callers := by cases prepared.segment <;> assumption
    have pFacts := facts_after facts pFrame pCallers pEffect (pAgree _ _ cursorRead)
    have pMem : p.state.mem = c.state.mem := pEffect.1.2.1
    have pTodo : p.todo = .loopTest (prep k) (cond k) (ann k) (body k) previous :: tail := by
      cases prepared.segment <;> assumption
    have test : evalBool p.frame p.state (cond k) = .ok (admit a p.state.mem cursor finish) := by
      rw [cond_shape]
      change (p.frame.read p.state (flag k) >>= Value.asBool) = _
      rw [pAgree _ _ flagRead]
      simp only [Bind.bind,Except.bind,Value.asBool,pMem]
      rfl
    by_cases positive : admit a p.state.mem cursor finish = true
    · have admitted := positive
      simp only [admit,Bool.and_eq_true,decide_eq_true_eq] at admitted
      have inside : cursor < finish := admitted.1
      have testTrue : evalBool p.frame p.state (cond k) = .ok true := by rw [test,positive]
      let measure := finish-cursor
      let bodyBase := {p with todo := .loopNext (prep k) (cond k) (ann k) (body k) [measure] :: tail}
      have checkStep := Hoare.CoreRules.step_loopTest_true (prep := prep k) (cond := cond k)
        (body := body k) (previous := previous) lexerS3 {p with todo := tail} measure testTrue
        (by rw [loop_iteration]; rfl) (loop_rankchecks k (facts_todo pFacts tail) hc hf) (loop_extra k)
        (loop_rank_sign k p) (loop_rank k (facts_todo pFacts tail) hc hf) (by dsimp [measure]; omega) decrease
      change step lexerS3 {p with todo := .loopTest (prep k) (cond k) (ann k) (body k) previous :: tail} =
        .next {bodyBase with todo := .stmt (body k) :: bodyBase.todo} at checkStep
      rw [Split.restore_todo pTodo] at checkStep
      have testPath := Hoare.CoreRules.ReadPath.todoStep lexerS3 a keep p checkStep
      obtain ⟨be,bodyExec,newRead⟩ := body_certificate k a p.state.mem cursor finish hn inside hf
      obtain ⟨b,increment,bFrame,bEffect,bAgree,_⟩ := exec_sound a bodyBase (body k)
        (env cursor finish) be pFacts.shape pFacts.distinct pFacts.source pFacts.inputs bodyExec
      have bCallers : b.callers = p.callers := by cases increment.segment <;> assumption
      have bFacts := facts_after pFacts bFrame bCallers bEffect (bAgree _ _ newRead)
      have bMem : b.state.mem = c.state.mem := bEffect.1.2.1.trans pMem
      have bTodo : b.todo = .loopNext (prep k) (cond k) (ann k) (body k) [measure] :: tail := by
        cases increment.segment <;> assumption
      let nextHead := {b with todo := .loopHead (prep k) (cond k) (ann k) (body k) (some [measure]) :: tail}
      have back : step lexerS3 b = .next nextHead := by
        have h := Hoare.CoreRules.step_loopNext (prep := prep k) (cond := cond k) (ann := ann k)
          (body := body k) (rank := [measure]) lexerS3 {b with todo := tail}
        change step lexerS3 {b with todo := .loopNext (prep k) (cond k) (ann k) (body k) [measure] :: tail} =
          .next nextHead at h
        rwa [Split.restore_todo bTodo] at h
      have stepPath := prefixPath.trans (testPath.trans
        ((Hoare.CoreRules.Checked.readPath increment bFrame bEffect).trans
          (Hoare.CoreRules.ReadPath.todoStep lexerS3 a keep b back)))
      obtain ⟨t,next,remaining,tFacts,tTodo,lower,upper,stopped,digits⟩ :=
        ih (finish-(cursor+1)) (by omega) (cursor+1) nextHead (some [measure]) rfl (facts_todo bFacts _) (by omega)
          rfl (Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩)
      refine ⟨t,next,stepPath.trans remaining,tFacts,tTodo,by omega,upper,?_,?_⟩
      · simpa only [nextHead,bMem] using stopped
      · intro j hj hnext
        by_cases same : j = cursor
        · subst j; simpa only [pMem] using admitted.2
        · have digit := digits j (by omega) hnext
          simpa only [nextHead,bMem] using digit
    · have stopped : admit a p.state.mem cursor finish = false := Bool.eq_false_iff.mpr positive
      have testFalse : evalBool p.frame p.state (cond k) = .ok false := by rw [test,stopped]
      have exit := Hoare.CoreRules.step_loopTest_false (prep := prep k) (ann := ann k)
        (body := body k) (previous := previous) lexerS3 {p with todo := tail} testFalse
      change step lexerS3 {p with todo := .loopTest (prep k) (cond k) (ann k) (body k) previous :: tail} =
        .next {p with todo := tail} at exit
      rw [Split.restore_todo pTodo] at exit
      refine ⟨{p with todo := tail},cursor,prefixPath.trans (Hoare.CoreRules.ReadPath.todoStep lexerS3 a keep p exit),
        facts_todo pFacts _,rfl,Nat.le_refl _,hc,?_,?_⟩
      · simpa only [pMem] using stopped
      · intro j hj hlast; omega

 theorem digit_loop (k : Loop) (a : EntryInput) (c : Config) (cursor finish : Nat)
    (facts : Facts a c cursor finish) (hc : cursor ≤ finish) (hf : finish ≤ a.n) :
    ∃ t next, Checked lexerS3 a (loopCode k) c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ Facts a t next finish ∧
      cursor ≤ next ∧ next ≤ finish ∧ admit a c.state.mem next finish = false ∧
      (∀ j, cursor ≤ j → j < next → digitByte (byteAt a c.state.mem j) = true) := by
  let initial := {c with todo := .loopHead (prep k) (cond k) (ann k) (body k) none :: c.todo}
  obtain ⟨t,next,path,tFacts,tTodo,lower,upper,stop,digits⟩ :=
    digit_loop_head k a finish c.todo hf (finish-cursor) cursor initial none rfl (facts_todo facts _) hc rfl (Or.inl rfl)
  obtain ⟨n,hp,hs,hm,hframe,hcallers,heffect⟩ := path
  refine ⟨t,next,?_,hframe,heffect,tFacts,lower,upper,stop,digits⟩
  rw [loop_shape]
  exact Hoare.CoreRules.checked_while_from_path lexerS3 a c (cond k)
    ⟨n,hp,hs,hm,hframe,hcallers,heffect⟩ tTodo

#print axioms digit_loop_head
#print axioms digit_loop
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
