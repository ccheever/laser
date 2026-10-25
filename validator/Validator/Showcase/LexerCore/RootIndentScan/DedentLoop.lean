import Validator.Showcase.LexerCore.RootIndentScan.DedentBody

/-!
[inferred] Dedent emissions spend at most one token per popped level. The loop
index advances even after token suppression, retaining the unused credit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose finite structural emissions from the helper summary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def emittedBy (s : LexState) (i : Nat) : LexState := {s with ntok := s.ntok+(if s.nref = 0 then i else 0)}

theorem emittedBy_zero (s : LexState) : emittedBy s 0 = s := by cases s; simp [emittedBy]
theorem emittedBy_succ (s : LexState) (i : Nat) :
    {emittedBy s i with ntok := (emittedBy s i).ntok+(if (emittedBy s i).nref = 0 then 1 else 0)} =
      emittedBy s (i+1) := by
  by_cases clean : s.nref = 0 <;> simp [emittedBy,clean,Nat.add_assoc]

theorem dedent_loop_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config) (l : Line)
    (s : LexState) (count savedDepth indent popped : Nat) (rest : List Task)
    (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld indent)) (range : Inputs c (dedentRangeCode.inputs 0 popped))
    (credit : Credit a s.ntok popped) (limit : popped ≤ 5793)
    (todo : c.todo = .stmt dedentLoop :: rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ LineContext a t l (emittedBy s popped) count savedDepth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) := by
  let readonly := dedentProtected ++ ["$rangeCursor243"]
  let Inv := fun c i => LineContext a c l (emittedBy s i) count savedDepth ∧
    IndentStack a c a.scratch count l.pos ∧ Inputs c (indentHeld indent) ∧
    Inputs c (dedentRangeCode.inputs i popped) ∧ Credit a (emittedBy s i).ntok (popped-i)
  have localInv : ∀ c t i, Inv c i → Path a c t → LocalEffect c.frame readonly c.state t.state → Inv t i := by
    intro before after i inv path effect
    rcases inv with ⟨ctx,stack,held,range,credit⟩
    exact ⟨ctx.read_same path (ReadEffect.localUpdate effect)
        (by simp [readonly,dedentProtected,tabProtected,LexState.values,LexState.names])
        (by simp [readonly,carryNames,dedentProtected,tabProtected]),
      read_stack_move (ReadEffect.localUpdate effect) stack,
      local_inputs effect path.effect.1 held (by simp [readonly,indentHeld,dedentProtected]),
      local_inputs effect path.effect.1 range (by simp [readonly,dedentRangeCode,RangeCode.inputs,dedentProtected]),credit⟩
  have body : ∀ before i rest rank, Inv before i → i < popped → Inputs before [(dedentRangeCode.index,u64 i)] →
      before.todo = .stmt dedentRangeCode.body :: .loopNext dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body [rank] :: rest →
      ∃ t, Path a before t ∧ t.todo = .loopNext dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body [rank] :: rest ∧ Inv t (i+1) := by
    intro before i rest rank inv more indexInput todo
    rcases inv with ⟨ctx,stack,held,range,credit⟩
    obtain ⟨t,path,todo,ctx,stack,held,range,credit⟩ := dedent_body_path a helpers before l (emittedBy s i)
      count savedDepth indent i popped (.loopNext dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body [rank] :: rest)
      ctx stack held range credit more limit todo
    exact ⟨t,path,todo,by simpa only [emittedBy_succ] using ctx,stack,held,range,
      by rw [← congrArg LexState.ntok (emittedBy_succ s i)]; exact credit⟩
  have initial : Inv c 0 := by
    simp only [Inv,emittedBy_zero,Nat.sub_zero]
    exact ⟨ctx,stack,held,range,credit⟩
  let start := {c with todo := .loopHead dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body none :: rest}
  have startPath : Path a c start := Split.Path.todoStep a ctx.current.2.1 (by
    have shape := dedent_range_shape
    simp only [step,perform,todo,← shape,RangeCode.loop,performStmt,Pure.pure,Except.pure])
  obtain ⟨t,path,todo,ctx,stack,held,_,_⟩ := range_loop_path a dedentRangeCode popped limit readonly
    (by simp [readonly,dedentRangeCode,dedentProtected,tabProtected,LexState.names])
    (by simp [readonly,LaserFragment.fn_935,paramNames,dedentProtected,tabProtected]) Inv
    (fun c i inv => inv.1.current.2.1) (fun c i inv => inv.2.2.2.1) localInv body start 0 none rest
    (localInv c start 0 initial startPath (LocalEffect.refl _ _ _)) (Nat.zero_le _) (Or.inl rfl) rfl
  exact ⟨t,startPath.trans path,todo,ctx,stack,held⟩

#print axioms dedent_loop_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
