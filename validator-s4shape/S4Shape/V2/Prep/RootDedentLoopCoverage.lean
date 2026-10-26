import S4Shape.V2.Prep.RootDedentBodyCoverage

-- @ref LLP 0002.003#118-s4-the-route — retain source coverage in the frozen pop/dedent continuation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false

theorem root_dedent_loop_covered (a : EntryInput) (helpers : HelperSummaries a) (c : Config) (l : Line)
    (s : LexState) (pre : RootPre a entry) (source : RootSourceAt entry c) (count savedDepth indent popped : Nat) (rest : List Task)
    (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld indent)) (range : Inputs c (dedentRangeCode.inputs 0 popped))
    (credit : Credit a s.ntok popped) (limit : popped ≤ 5793)
    (todo : c.todo = .stmt dedentLoop :: rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ LineContext a t l (emittedBy s popped) count savedDepth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) ∧ RootCoveredPath a entry c t := by
  let readonly := dedentProtected ++ ["$rangeCursor243"]
  let Inv := fun c i => LineContext a c l (emittedBy s i) count savedDepth ∧
    IndentStack a c a.scratch count l.pos ∧ Inputs c (indentHeld indent) ∧
    Inputs c (dedentRangeCode.inputs i popped) ∧ Credit a (emittedBy s i).ntok (popped-i)
  have localInv : ∀ c t i, Inv c i → Path a c t → CoreRules.LocalEffect c.frame readonly c.state t.state → Inv t i := by
    intro before after i inv path effect
    rcases inv with ⟨ctx,stack,held,range,credit⟩
    exact ⟨ctx.read_same path (CoreRules.ReadEffect.localUpdate effect)
        (by simp [readonly,dedentProtected,tabProtected,LexState.values,LexState.names])
        (by simp [readonly,carryNames,dedentProtected,tabProtected]),
      read_stack_move (CoreRules.ReadEffect.localUpdate effect) stack,
      local_inputs effect path.effect.1 held (by simp [readonly,indentHeld,dedentProtected]),
      local_inputs effect path.effect.1 range (by simp [readonly,dedentRangeCode,RangeCode.inputs,dedentProtected]),credit⟩
  have body : ∀ before i rest rank, Inv before i → RootSourceAt entry before → i < popped → Inputs before [(dedentRangeCode.index,u64 i)] →
      before.todo = .stmt dedentRangeCode.body :: .loopNext dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body [rank] :: rest →
      ∃ t, RootCoveredPath a entry before t ∧ t.todo = .loopNext dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body [rank] :: rest ∧ Inv t (i+1) := by
    intro before i rest rank inv sourceHere more indexInput todo
    rcases inv with ⟨ctx,stack,held,range,credit⟩
    obtain ⟨t,path,todo,ctx,stack,held,range,credit,covered⟩ := root_dedent_body_covered a helpers before l (emittedBy s i)
      pre sourceHere count savedDepth indent i popped (.loopNext dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body [rank] :: rest)
      ctx stack held range credit more limit todo
    exact ⟨t,covered,todo,by simpa only [emittedBy_succ] using ctx,stack,held,range,
      by rw [← congrArg LexState.ntok (emittedBy_succ s i)]; exact credit⟩
  have initial : Inv c 0 := by
    simp only [Inv,emittedBy_zero,Nat.sub_zero]
    exact ⟨ctx,stack,held,range,credit⟩
  let start := {c with todo := .loopHead dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body none :: rest}
  have startPath : Path a c start := Split.Path.todoStep a ctx.current.2.1 (by
    have shape := dedent_range_shape
    simp only [step,perform,todo,← shape,RangeCode.loop,performStmt,Pure.pure,Except.pure])
  have startCov : RootCoveredPath a entry c start := root_covered_of_no_allocation startPath rfl
  obtain ⟨t,path,todo,ctx,stack,held,_,_⟩ := root_range_loop_covered a entry dedentRangeCode popped limit readonly
    (by simp [readonly,dedentRangeCode,dedentProtected,tabProtected,LexState.names])
    (by simp [readonly,LaserFragment.fn_935,paramNames,dedentProtected,tabProtected]) Inv
    (fun c i inv => inv.1.current.2.1) (fun c i inv => inv.2.2.2.1) localInv body start 0 none rest
    (localInv c start 0 initial startPath (CoreRules.LocalEffect.refl _ _ _)) (source.after startCov) (Nat.zero_le _) (Or.inl rfl) rfl
  exact ⟨t,startPath.trans path.path,todo,ctx,stack,held,startCov.trans path⟩


#print axioms root_dedent_loop_covered
end S4Shape.Callee
