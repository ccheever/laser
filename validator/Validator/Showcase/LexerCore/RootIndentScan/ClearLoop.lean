import Validator.Showcase.LexerCore.RootIndentScan.ClearBody

/-!
[inferred] Compose the actual attribute-clearing range using the same finite
checked driver as dedent emission.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite attribute writes preserve live and saved resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem clear_loop_path (a : EntryInput) (c : Config) (l : Line) (s : LexState)
    (count savedDepth indent : Nat) (rest : List Task)
    (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld indent)) (range : Inputs c (clearRangeCode.inputs 0 count))
    (todo : c.todo = .stmt clearLoop :: rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ LineContext a t l s count savedDepth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) := by
  let readonly := clearProtected ++ ["$rangeCursor250"]
  let Inv := fun c i => LineContext a c l s count savedDepth ∧ IndentStack a c a.scratch count l.pos ∧
    Inputs c (indentHeld indent) ∧ Inputs c (clearRangeCode.inputs i count)
  have localInv : ∀ c t i, Inv c i → Path a c t → LocalEffect c.frame readonly c.state t.state → Inv t i := by
    intro before after i inv path effect
    rcases inv with ⟨ctx,stack,held,range⟩
    exact ⟨ctx.read_same path (ReadEffect.localUpdate effect)
        (by simp [readonly,clearProtected,tabProtected,LexState.values,LexState.names])
        (by simp [readonly,carryNames,clearProtected,tabProtected]),
      read_stack_move (ReadEffect.localUpdate effect) stack,
      local_inputs effect path.effect.1 held (by simp [readonly,indentHeld,clearProtected]),
      local_inputs effect path.effect.1 range (by simp [readonly,clearRangeCode,RangeCode.inputs,clearProtected])⟩
  have body : ∀ before i rest rank, Inv before i → i < count → Inputs before [(clearRangeCode.index,u64 i)] →
      before.todo = .stmt clearRangeCode.body :: .loopNext clearRangeCode.prep clearRangeCode.cond clearRangeCode.ann clearRangeCode.body [rank] :: rest →
      ∃ t, Path a before t ∧ t.todo = .loopNext clearRangeCode.prep clearRangeCode.cond clearRangeCode.ann clearRangeCode.body [rank] :: rest ∧ Inv t (i+1) := by
    intro before i rest rank inv more index todo
    exact clear_body_path a before l s count savedDepth indent i
      (.loopNext clearRangeCode.prep clearRangeCode.cond clearRangeCode.ann clearRangeCode.body [rank] :: rest)
      inv.1 inv.2.1 inv.2.2.1 inv.2.2.2 index more todo
  let start := {c with todo := .loopHead clearRangeCode.prep clearRangeCode.cond clearRangeCode.ann clearRangeCode.body none :: rest}
  have startPath : Path a c start := Split.Path.todoStep a ctx.current.2.1 (by
    simp only [step,perform,todo,← clear_range_shape,RangeCode.loop,performStmt,Pure.pure,Except.pure])
  obtain ⟨t,path,todo,ctx,stack,held,_⟩ := range_loop_path a clearRangeCode count stack.2.1 readonly
    (by simp [readonly,clearRangeCode,clearProtected,tabProtected,LexState.names])
    (by simp [readonly,LaserFragment.fn_935,paramNames,clearProtected,tabProtected]) Inv
    (fun c i inv => inv.1.current.2.1) (fun c i inv => inv.2.2.2) localInv body start 0 none rest
    (localInv c start 0 ⟨ctx,stack,held,range⟩ startPath (LocalEffect.refl _ _ _)) (Nat.zero_le _) (Or.inl rfl) rfl
  exact ⟨t,startPath.trans path,todo,ctx,stack,held⟩

#print axioms clear_loop_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
