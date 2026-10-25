import Validator.Showcase.LexerCore.RootRecovery.LoopChecks

/-!
[inferred] Induction over remaining saved records composes actual finite
paths. Each admitted back edge strictly decreases the frozen size rank.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — total snapshot restoration.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

private theorem loop_finish (a : EntryInput) (remaining : Nat) :
    ∀ (c : Config) (s : LexState) (count savedDepth next refusal badCol i : Nat) (previous : Option (List Nat)),
      count-i = remaining → CopyInv a c s count savedDepth next refusal badCol i →
      Inputs c (loopEnv a s count savedDepth next refusal badCol i) → i ≤ count →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      ∃ t, Path a { c with todo := .loopHead copyPrep copyTest copyAnn copyBody previous :: c.todo } t ∧
        CopyInv a t s count savedDepth next refusal badCol count ∧ t.todo = c.todo := by
  induction remaining with
  | zero =>
    intro c s count savedDepth next refusal badCol i previous remaining inv reads upper decrease
    have eq : i = count := by omega
    obtain ⟨t,path,tInv,tReads,todo⟩ := admission a c s count savedDepth next refusal badCol i previous
      inv reads upper decrease
    exact ⟨t,path,by simpa only [eq] using tInv,by simpa [eq] using todo⟩
  | succ remaining ih =>
    intro c s count savedDepth next refusal badCol i previous remainingEq inv reads upper decrease
    have inside : i < count := by omega
    obtain ⟨p,admitted,pInv,pReads,pTodo⟩ := admission a c s count savedDepth next refusal badCol i previous
      inv reads upper decrease
    let nextMarker := Task.loopNext copyPrep copyTest copyAnn copyBody [9007199254740991-i]
    have bodyTodo : p.todo = .stmt copyBody :: nextMarker :: c.todo := by simpa [inside,nextMarker] using pTodo
    obtain ⟨q,body,qInv,effect,qReads⟩ := body_checked
      (c := { p with todo := nextMarker :: c.todo }) (pInv.todo _) pReads inside
    have bodyPath : Path a p q := by
      have eq : { p with todo := .stmt copyBody :: nextMarker :: c.todo } = p := Split.restore_todo bodyTodo
      simpa only [eq] using checked_path body effect
    have qTodo : q.todo = nextMarker :: c.todo := by cases body.segment with | normal _ rest _ => exact rest
    have nextStep : step lexerS3 q = .next { q with todo :=
        (Task.loopHead copyPrep copyTest copyAnn copyBody (some [9007199254740991-i]) :: c.todo) } := by
      have step := CoreRules.step_loopNext lexerS3 { q with todo := c.todo }
        (prep := copyPrep) (cond := copyTest) (ann := copyAnn) (body := copyBody)
        (rank := [9007199254740991-i])
      have eq : { q with todo := .loopNext copyPrep copyTest copyAnn copyBody [9007199254740991-i] :: c.todo } = q :=
        Split.restore_todo qTodo
      simpa only [eq] using step
    have back := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a qInv.ready.live nextStep
    have lowerRank : 9007199254740991-(i+1) < 9007199254740991-i := by
      have bound := inv.ready.saved.2.1
      omega
    obtain ⟨t,rest,tInv,tTodo⟩ := ih { q with todo := c.todo } s count savedDepth next refusal badCol
      (i+1) (some [9007199254740991-i]) (by omega) (qInv.todo _) qReads (by omega)
      (Or.inr ⟨_,rfl,lowerRank⟩)
    exact ⟨t,admitted.trans (bodyPath.trans (back.trans rest)),tInv,tTodo⟩

theorem copy_loop_checked (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol : Nat) (ready : Ready a c s count savedDepth next refusal badCol)
    (reads : Inputs c (loopEnv a s count savedDepth next refusal badCol 0)) :
    ∃ t, Hoare.Checked lexerS3 a copyLoop c .normal [] t ∧
      Ready a t s count savedDepth next refusal badCol ∧
      IndentStack a t a.scratch count s.base ∧ Effect LaserFragment.fn_935 c t (rootWrites a) := by
  have inv : CopyInv a c s count savedDepth next refusal badCol 0 :=
    ⟨ready,by intro j hj; omega,by intro j hj; omega⟩
  obtain ⟨t,path,tInv,todo⟩ := loop_finish a count c s count savedDepth next refusal badCol 0 none
    (by omega) inv reads (Nat.zero_le _) (Or.inl rfl)
  have firstStep := step_while lexerS3 c copyPrep copyBody copyTest copyAnn
  have first := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a (Split.live_todo ready.live _) firstStep
  have whole := first.trans path
  refine ⟨t,?_,tInv.ready,stack_transport tInv.ready.saved tInv.prefixLevels tInv.copied,whole.effect⟩
  refine ⟨whole.count,?_,whole.safe,whole.immutable⟩
  rw [loop_shape]
  exact .normal whole.steps todo whole.effect.2.1

#print axioms copy_loop_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
