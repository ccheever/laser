import Validator.Showcase.LexerCore.RootIndentScan.ReinsertStores
import Validator.Showcase.LexerCore.RootIndentScan.Reinsert
import Validator.Showcase.LexerCore.RootIndentScan.ContextMoves
import Validator.Showcase.LexerCore.RootIndentScan.DedentBody

/-!
[inferred] Reinsert a smaller attribute-only level using the old stack's
charge; the previous top is replaced rather than charged as a fresh push.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reuse the proved replacement charge.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem reinsert_path (a : EntryInput) (c : Config) (l : Line) (s : LexState)
    (count savedDepth : Nat) (rest : List Task)
    (ctx : LineContext a c l s count savedDepth)
    (oldStack : IndentStack a c a.scratch (count+1) s.base) (positive : 1 ≤ count)
    (larger : levelIndent c a.scratch (count-1) < l.pos-s.base)
    (smaller : l.pos-s.base < levelIndent c a.scratch count)
    (held : Inputs c (indentHeld (l.pos-s.base)))
    (todo : c.todo = .stmt reinsertBranch :: rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ LineContext a t l s (count+1) savedDepth ∧
      IndentStack a t a.scratch (count+1) l.pos ∧ Inputs t (indentHeld (l.pos-s.base)) := by
  have envInputs : Inputs c (reinsertEnv count (l.pos-s.base)) := by
    intro nv member
    simp only [reinsertEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact ctx.current.2.2.2.2.1 _ (by simp)
    · exact held _ (by simp [indentHeld])
  have inside : count < 5793 := by have := oldStack.2.1; omega
  obtain ⟨t,walked,afterTodo,rel,agree⟩ := stores_prefix a c reinsertBranch rest ctx.current.2.1 ctx.current.1
    todo (agrees_of_inputs envInputs) (reinsert_stores_exec a c.state count (l.pos-s.base) inside)
  have effect := store_effect a c t _ ctx.current.2.1 walked.callers rel
    (by simp [LaserFragment.fn_935,paramNames,reinsertProtected,routeProtected,admitProtected,tabProtected])
    (reinsert_model_bytes a c.state count (l.pos-s.base) (levels_region_properties ctx.current.1).1 inside)
  have path := walked.path (effect.weaken (level_range_root a count inside))
  have stateInputs := store_inputs rel ctx.current.2.2.2.2.1.append.1
    (by simp [LexState.values,reinsertProtected,routeProtected,admitProtected,tabProtected])
  have countInput : Inputs t [("count@5214",u64 (count+1))] := by
    apply inputs_of_agrees agree
    simp [reinsertAfterEnv,Symbolic.read,Option.toExcept]
  have afterCtx := ctx.level_move path effect (level_range_contains inside) (stateInputs.join countInput)
    (carry_store_relation rel (by simp [carryNames,reinsertProtected,routeProtected,admitProtected,tabProtected]))
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
  have posBound : l.pos ≤ a.n := by
    have := ctx.facts.2.2.2.1; have := ctx.facts.2.2.2.2.1; have := ctx.facts.2.2.2.2.2.1; omega
  have maxInput : a.n ≤ 16777214 := ctx.current.1.1.1.1
  have indexEq : count+1-2 = count-1 := by omega
  have modelStack := put_level_reinsert a c (count+1) s.base l.pos ⟨"lexer.lsr",267,11,[]⟩
    oldStack (by omega) basePos posBound
    (by rw [indexEq]; exact larger)
    (by simpa only [Nat.add_sub_cancel] using smaller) (levels_region_properties ctx.current.1).1 maxInput
  have memory : t.state.mem = (putLevel a c.state count (l.pos-s.base) true ⟨"lexer.lsr",267,11,[]⟩).mem := rel.2.2.1
  have initialized : t.state.initialized = (putLevel a c.state count (l.pos-s.base) true ⟨"lexer.lsr",267,11,[]⟩).initialized := rel.2.2.2.1
  have sameStack : IndentStack a t a.scratch (count+1) l.pos :=
    stack_same_bytes memory initialized (by simpa only [Nat.add_sub_cancel] using modelStack)
  exact ⟨t,path,afterTodo,afterCtx,sameStack,
    store_inputs rel held (by simp [indentHeld,reinsertProtected,routeProtected,admitProtected,tabProtected])⟩

#print axioms reinsert_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
