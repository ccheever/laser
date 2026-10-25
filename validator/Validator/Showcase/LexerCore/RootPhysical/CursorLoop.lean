import Validator.Showcase.LexerCore.RootPhysical.Common

/-!
[inferred] Both physical-line searches increment one bounded cursor. The
callbacks prove real preparation/body segments and every frozen annotation;
well-founded induction supplies their finite composition.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — independently checked cursor-loop termination.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem cursor_while (a : EntryInput) (prep body : Stmt) (cond : Expr) (ann : LoopAnn)
    (limit : Nat) (limitBound : limit < 2^64) (test : Nat → Bool)
    (inv : Frame → State → Nat → Prop)
    (header : ∀ (c : Config) (i : Nat), inv c.frame c.state i →
      checkClauses c.frame c.state ann.invariants = .ok none)
    (prepare : ∀ (c : Config) (i : Nat), inv c.frame c.state i →
      ∃ t, Checked lexerS3 a prep c .normal [] t ∧ t.frame = c.frame ∧
        ReadEffect keep c.frame c.state t.state ∧ inv t.frame t.state i ∧
        evalBool t.frame t.state cond = .ok (test i))
    (ranks : ∀ (c : Config) (i : Nat), inv c.frame c.state i →
      checkClauses c.frame c.state ann.iterationInvariants = .ok none ∧
      checkClauses c.frame c.state ann.rankChecks = .ok none ∧
      ann.extraRanks = [] ∧ rankSign c.frame ann.rank = .ok .unsigned ∧
      eval c.frame c.state ann.rank = .ok (u64 (limit-i)))
    (advance : ∀ (c : Config) (i : Nat), inv c.frame c.state i → test i = true →
      i < limit ∧ ∃ t, Checked lexerS3 a body c .normal [] t ∧ t.frame = c.frame ∧
        ReadEffect keep c.frame c.state t.state ∧ inv t.frame t.state (i+1))
    (c : Config) (cursor : Nat) (previous : Option (List Nat))
    (bound : cursor ≤ limit) (initial : inv c.frame c.state cursor)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) :
    ∃ t finish, ReadPath lexerS3 a keep
      {c with todo := .loopHead prep cond ann body previous :: c.todo} t ∧
      inv t.frame t.state finish ∧ test finish = false ∧ t.todo = c.todo := by
  suffices ∀ rank (c : Config) cursor previous, limit-cursor = rank → cursor ≤ limit →
      inv c.frame c.state cursor →
      (previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) →
      ∃ t finish, ReadPath lexerS3 a keep
        {c with todo := .loopHead prep cond ann body previous :: c.todo} t ∧
        inv t.frame t.state finish ∧ test finish = false ∧ t.todo = c.todo by
    exact this _ c cursor previous rfl bound initial decrease
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro c cursor previous rankEq bound initial decrease
    let d := {c with todo := .loopTest prep cond ann body previous :: c.todo}
    have first := ReadPath.todoStep lexerS3 a keep
      {c with todo := .loopHead prep cond ann body previous :: c.todo}
      (step_loopHead lexerS3 c (header c cursor initial))
    obtain ⟨middle,checked,frame,effect,middleInv,truth⟩ := prepare d cursor initial
    have prepared := checked.readPath frame effect
    have joined := first.trans prepared
    have rest : middle.todo = .loopTest prep cond ann body previous :: c.todo := by
      cases checked.segment with | normal _ rest _ => exact rest
    have restored := Split.restore_todo rest
    cases ht : test cursor with
    | false =>
      have transition := step_loopTest_false (prep := prep) (body := body) (ann := ann)
        (previous := previous) lexerS3 {middle with todo := c.todo} (by simpa [ht] using truth)
      have transition' : step lexerS3 middle = .next {middle with todo := c.todo} := by
        simpa only [restored] using transition
      exact ⟨_,cursor,joined.trans (ReadPath.todoStep lexerS3 a keep middle transition'),middleInv,ht,rfl⟩
    | true =>
      obtain ⟨iteration,checks,extra,sign,measure⟩ := ranks middle cursor middleInv
      have transition := step_loopTest_true (prep := prep) (body := body) (previous := previous)
        lexerS3 {middle with todo := c.todo} (limit-cursor) (by simpa [ht] using truth)
        iteration checks extra sign measure (by omega) decrease
      have transition' : step lexerS3 middle = .next
          {middle with todo := .stmt body :: .loopNext prep cond ann body [limit-cursor] :: c.todo} := by
        simpa only [restored] using transition
      have entered := joined.trans (ReadPath.todoStep lexerS3 a keep middle transition')
      let e := {middle with todo := .loopNext prep cond ann body [limit-cursor] :: c.todo}
      obtain ⟨inside,after,bodyChecked,afterFrame,afterEffect,afterInv⟩ := advance e cursor middleInv ht
      have bodyPath := bodyChecked.readPath afterFrame afterEffect
      have advanced := entered.trans bodyPath
      have afterTodo : after.todo = .loopNext prep cond ann body [limit-cursor] :: c.todo := by
        cases bodyChecked.segment with | normal _ rest _ => exact rest
      have nextTransition : step lexerS3 after = .next
          {after with todo := .loopHead prep cond ann body (some [limit-cursor]) :: c.todo} := by
        have law := step_loopNext (prep := prep) (cond := cond) (ann := ann) (body := body)
          (rank := [limit-cursor]) lexerS3 {after with todo := c.todo}
        simpa only [Split.restore_todo afterTodo] using law
      have nextPath := advanced.trans (ReadPath.todoStep lexerS3 a keep after nextTransition)
      obtain ⟨t,finish,suffix,finalInv,stopped,finalTodo⟩ := ih (limit-(cursor+1)) (by omega)
        {after with todo := c.todo} (cursor+1) (some [limit-cursor]) rfl (by omega) afterInv
        (Or.inr ⟨limit-cursor,rfl,by omega⟩)
      exact ⟨t,finish,nextPath.trans suffix,finalInv,stopped,finalTodo⟩

#print axioms cursor_while
end Validator.Showcase.FragmentV1.Lexer.RootPhysical
