import Validator.Showcase.LexerCore.RootEof.LoopChecks

/-!
[inferred] Induction over the remaining range iterations composes the exact
finite checked paths. The stored count is preserved even as its debt is spent.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge the live dedent debt before the final token.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

private theorem loop_finish (a : EntryInput) (helpers : HelperSummaries a) (remaining : Nat) :
    ∀ (c : Config) (s : LexState) (count consumed i : Nat) (previous : Option (List Nat)),
      count-i = remaining → Ready a c s count consumed (count-i+1) →
      Inputs c (loopEnv a s count consumed i) → s.nref = 0 → 1 ≤ i → i ≤ count →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      ∃ t, Path a { c with todo := .loopHead loopPrep loopTest loopAnn loopBody previous :: c.todo } t ∧
        Ready a t (emitted s (count-i)) count consumed 1 ∧
        Inputs t (loopEnv a (emitted s (count-i)) count consumed count) ∧ t.todo = c.todo := by
  induction remaining with
  | zero =>
    intro c s count consumed i previous remaining ready reads enabled lower upper decrease
    have eq : i = count := by omega
    obtain ⟨t,path,tReady,tReads,todo⟩ := admission a c s count consumed i (count-i+1)
      previous ready reads lower upper decrease
    refine ⟨t,path,?_,?_,?_⟩
    · simpa [remaining,emitted] using tReady
    · simpa [remaining,eq,emitted] using tReads
    · simpa [eq] using todo
  | succ remaining ih =>
    intro c s count consumed i previous remainingEq ready reads enabled lower upper decrease
    have inside : i < count := by omega
    obtain ⟨p,admitted,pReady,pReads,pTodo⟩ := admission a c s count consumed i (count-i+1)
      previous ready reads lower upper decrease
    let marker := Task.loopNext loopPrep loopTest loopAnn loopBody [9007199254740991-i]
    have bodyTodo : p.todo = .stmt loopBody :: marker :: c.todo := by simpa [inside,marker] using pTodo
    obtain ⟨q,body,qReady,effect,qReads⟩ := body_checked a helpers { p with todo := marker :: c.todo }
      s count consumed i (pReady.todo _) pReads enabled lower inside
    have bodyPath : Path a p q := by
      have eq : { p with todo := .stmt loopBody :: marker :: c.todo } = p := Split.restore_todo bodyTodo
      simpa only [eq] using checked_path body effect
    have qTodo : q.todo = marker :: c.todo := by cases body.segment with | normal _ rest _ => exact rest
    have nextStep : step lexerS3 q = .next { q with todo :=
        (Task.loopHead loopPrep loopTest loopAnn loopBody (some [9007199254740991-i]) :: c.todo) } := by
      have step := CoreRules.step_loopNext lexerS3 { q with todo := c.todo }
        (prep := loopPrep) (cond := loopTest) (ann := loopAnn) (body := loopBody)
        (rank := [9007199254740991-i])
      have eq : { q with todo := .loopNext loopPrep loopTest loopAnn loopBody [9007199254740991-i] :: c.todo } = q :=
        Split.restore_todo qTodo
      simpa only [eq] using step
    have back := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a qReady.live nextStep
    have newReady : Ready a { q with todo := c.todo } (emitted s 1) count consumed (count-(i+1)+1) := by
      have eq : count-i = count-(i+1)+1 := by omega
      simpa only [eq] using qReady.todo c.todo
    have lowerRank : 9007199254740991-(i+1) < 9007199254740991-i := by
      have bound := ready.stack.2.1
      omega
    obtain ⟨t,rest,tReady,tReads,tTodo⟩ := ih { q with todo := c.todo } (emitted s 1) count consumed
      (i+1) (some [9007199254740991-i]) (by omega) newReady qReads enabled (by omega) (by omega)
      (Or.inr ⟨_,rfl,lowerRank⟩)
    have stateEq : emitted (emitted s 1) (count-(i+1)) = emitted s (count-i) := by
      have arithmetic : s.ntok+1+(count-(i+1)) = s.ntok+(count-i) := by omega
      simp only [emitted,arithmetic]
    refine ⟨t,admitted.trans (bodyPath.trans (back.trans rest)),?_,?_,tTodo⟩
    · simpa only [stateEq] using tReady
    · simpa only [stateEq] using tReads

theorem dedents_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (s : LexState) (count consumed : Nat) (ready : Ready a c s count consumed count)
    (reads : Inputs c (loopEnv a s count consumed 1)) (enabled : s.nref = 0) :
    ∃ t, CoreRules.Checked lexerS3 a dedents c .normal [] t ∧
      Ready a t (emitted s (count-1)) count consumed 1 ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) := by
  have lower := ready.stack.1
  have normalized : Ready a c s count consumed (count-1+1) := by
    simpa only [Nat.sub_add_cancel lower] using ready
  obtain ⟨t,path,tReady,reads,todo⟩ := loop_finish a helpers (count-1) c s count consumed 1 none
    rfl normalized reads enabled (by omega) lower (Or.inl rfl)
  have firstStep := step_while lexerS3 c loopPrep loopBody loopTest loopAnn
  have first := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a (Split.live_todo ready.live _) firstStep
  have whole := first.trans path
  refine ⟨t,?_,tReady,whole.effect⟩
  refine ⟨whole.count,?_,whole.safe,whole.immutable⟩
  rw [dedents_shape]
  exact .normal whole.steps todo whole.effect.2.1

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
