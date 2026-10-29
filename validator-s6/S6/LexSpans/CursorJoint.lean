import S6.ScanLine.LoopPrefix
import S6.ScanLine.LoopValues
import Validator.Showcase.LexerCore.RootPhysical.CursorLoop

/-!
[inferred] Pair an increasing IR cursor loop with its actual source loop, using
one decreasing-rank induction. Callbacks establish each preparation/body path;
no source completion or branch history is assumed.
-- @ref LLP 0002.003.001#8-the-s6-pilot — a shared loop bridge for physical and indentation searches.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare.CoreRules S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem cursor_joint (a : EntryInput) (prep body : Validator.Showcase.FragmentV1.Stmt)
    (cond : Validator.Showcase.FragmentV1.Expr) (ann : LoopAnn)
    (sourceCond : Surface.Expr) (sourceInv : List Surface.Expr) (sourceRank : Surface.Expr)
    (sourceBody : List Surface.Stmt)
    (limit : Nat) (limitBound : limit < 2^64) (test : Nat → Bool)
    (inv : Frame → State → Scope → Nat → Prop)
    (header : ∀ (c : Config) (s : Scope) (i : Nat), inv c.frame c.state s i →
      checkClauses c.frame c.state ann.invariants = .ok none)
    (prepare : ∀ (c : Config) (s : Scope) (i : Nat), inv c.frame c.state s i →
      ∃ t, Checked lexerS3 a prep c .normal [] t ∧ t.frame = c.frame ∧
        ReadEffect RootPhysical.keep c.frame c.state t.state ∧ inv t.frame t.state s i ∧
        evalBool t.frame t.state cond = .ok (test i))
    (ranks : ∀ (c : Config) (s : Scope) (i : Nat), inv c.frame c.state s i →
      checkClauses c.frame c.state ann.iterationInvariants = .ok none ∧
      checkClauses c.frame c.state ann.rankChecks = .ok none ∧ ann.extraRanks = [] ∧
      rankSign c.frame ann.rank = .ok .unsigned ∧ eval c.frame c.state ann.rank = .ok (u64 (limit-i)))
    (sourceTests : ∀ (c : Config) (s : Scope) (i : Nat), inv c.frame c.state s i →
      ExprPath fullLayouts fullProgram sourceCond s (.bool (test i)) s)
    (sourceClauses : ∀ (c : Config) (s : Scope) (i : Nat), inv c.frame c.state s i →
      ClausesHold fullLayouts fullProgram sourceInv s)
    (sourceRanks : ∀ (c : Config) (s : Scope) (i : Nat), inv c.frame c.state s i →
      ExprPath fullLayouts fullProgram sourceRank s (Val.nat .size (limit-i)) s)
    (advance : ∀ (c : Config) (s : Scope) (i : Nat), inv c.frame c.state s i → test i = true →
      i < limit ∧ ∃ t final, Checked lexerS3 a body c .normal [] t ∧ t.frame = c.frame ∧
        ReadEffect RootPhysical.keep c.frame c.state t.state ∧ inv t.frame t.state final (i+1) ∧
        BodyPath fullLayouts fullProgram sourceBody s .normal final)
    (c : Config) (s : Scope) (cursor : Nat) (previous : Option (List Nat))
    (bound : cursor ≤ limit) (initial : inv c.frame c.state s cursor)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) :
    ∃ t final finish, ReadPath lexerS3 a RootPhysical.keep
      {c with todo := .loopHead prep cond ann body previous::c.todo} t ∧
      inv t.frame t.state final finish ∧ test finish = false ∧ t.todo = c.todo ∧
      LoopPrefix fullLayouts fullProgram sourceCond sourceInv sourceRank sourceBody
        (sourcePrevious previous) s .normal final := by
  suffices ∀ rank (c : Config) s cursor previous, limit-cursor = rank → cursor ≤ limit →
      inv c.frame c.state s cursor →
      (previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) →
      ∃ t final finish, ReadPath lexerS3 a RootPhysical.keep
        {c with todo := .loopHead prep cond ann body previous::c.todo} t ∧
        inv t.frame t.state final finish ∧ test finish = false ∧ t.todo = c.todo ∧
        LoopPrefix fullLayouts fullProgram sourceCond sourceInv sourceRank sourceBody
          (sourcePrevious previous) s .normal final by
    exact this _ c s cursor previous rfl bound initial decrease
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro c s cursor previous rankEq bound initial decrease
    let d := {c with todo := .loopTest prep cond ann body previous::c.todo}
    have first := ReadPath.todoStep lexerS3 a RootPhysical.keep
      {c with todo := .loopHead prep cond ann body previous::c.todo}
      (step_loopHead lexerS3 c (header c s cursor initial))
    obtain ⟨middle,checked,frame,effect,middleInv,truth⟩ := prepare d s cursor initial
    have prepared := checked.readPath frame effect
    have joined := first.trans prepared
    have rest : middle.todo = .loopTest prep cond ann body previous::c.todo := by
      cases checked.segment with | normal _ rest _ => exact rest
    have restored := Split.restore_todo rest
    have sourceTest := sourceTests middle s cursor middleInv
    cases ht : test cursor with
    | false =>
      have transition := step_loopTest_false (prep := prep) (body := body) (ann := ann)
        (previous := previous) lexerS3 {middle with todo := c.todo} (by simpa [ht] using truth)
      have transition' : step lexerS3 middle = .next {middle with todo := c.todo} := by
        simpa only [restored] using transition
      exact ⟨_,s,cursor,joined.trans (ReadPath.todoStep lexerS3 a RootPhysical.keep middle transition'),
        middleInv,ht,rfl,LoopPrefix.stop (by simpa only [ht] using sourceTest)⟩
    | true =>
      obtain ⟨iteration,checks,extra,sign,measure⟩ := ranks middle s cursor middleInv
      have transition := step_loopTest_true (prep := prep) (body := body) (previous := previous)
        lexerS3 {middle with todo := c.todo} (limit-cursor) (by simpa [ht] using truth)
        iteration checks extra sign measure (by omega) decrease
      have transition' : step lexerS3 middle = .next
          {middle with todo := .stmt body::.loopNext prep cond ann body [limit-cursor]::c.todo} := by
        simpa only [restored] using transition
      have entered := joined.trans (ReadPath.todoStep lexerS3 a RootPhysical.keep middle transition')
      let e := {middle with todo := .loopNext prep cond ann body [limit-cursor]::c.todo}
      obtain ⟨inside,after,final,bodyChecked,afterFrame,afterEffect,afterInv,sourceBodyPath⟩ := advance e s cursor middleInv ht
      have bodyPath := bodyChecked.readPath afterFrame afterEffect
      have advanced := entered.trans bodyPath
      have afterTodo : after.todo = .loopNext prep cond ann body [limit-cursor]::c.todo := by
        cases bodyChecked.segment with | normal _ rest _ => exact rest
      have nextTransition : step lexerS3 after = .next
          {after with todo := .loopHead prep cond ann body (some [limit-cursor])::c.todo} := by
        have law := step_loopNext (prep := prep) (cond := cond) (ann := ann) (body := body)
          (rank := [limit-cursor]) lexerS3 {after with todo := c.todo}
        simpa only [Split.restore_todo afterTodo] using law
      have nextPath := advanced.trans (ReadPath.todoStep lexerS3 a RootPhysical.keep after nextTransition)
      obtain ⟨t,done,finish,suffix,finalInv,stopped,finalTodo,sourceSuffix⟩ := ih (limit-(cursor+1)) (by omega)
        {after with todo := c.todo} final (cursor+1) (some [limit-cursor]) rfl (by omega) afterInv
        (Or.inr ⟨limit-cursor,rfl,by omega⟩)
      refine ⟨t,done,finish,nextPath.trans suffix,finalInv,stopped,finalTodo,?_⟩
      exact LoopPrefix.next (by simpa only [ht] using sourceTest) (sourceRanks middle s cursor middleInv)
        (size_asInt (limit-cursor) (by omega)) (source_previous_valid decrease) sourceBodyPath (Or.inl rfl)
        (sourceClauses after final (cursor+1) afterInv) sourceSuffix

#print axioms cursor_joint
end S6.LexSpans
