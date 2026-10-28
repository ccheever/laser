import S6.LexSpans.LineAux
import S6.LexSpans.RangeJoint
import Validator.Showcase.LexerCore.RootIndentScan.ClearSyntax

/-!
[inferred] Clearing one flag retains the complete live and saved stack
invariants and all root scalar inputs, and advances the real range cursor.
-- @ref LLP 0002.003.001#8-the-s6-pilot — expose complete actual clear-body memory/init model.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem clear_body_exact (a : EntryInput) (c : Config) (l : Line) (s : LexState)
    (count savedDepth indent i : Nat) (rest : List Task)
    (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld indent)) (range : Inputs c (clearRangeCode.inputs i count))
    (index : Inputs c [("j@7724",u64 i)]) (inside : i < count)
    (todo : c.todo = .stmt (loopBody clearLoop) :: rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ LineContext a t l s count savedDepth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) ∧
      Inputs t (clearRangeCode.inputs (i+1) count) ∧
      t.state.mem = (clearModel a c.state i).mem ∧ t.state.initialized = (clearModel a c.state i).initialized := by
  have envInputs : Inputs c (clearEnv i) := by
    intro nv member
    simp only [clearEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact index _ (by simp)
    · exact range _ (by simp [clearRangeCode,RangeCode.inputs])
  obtain ⟨t,walked,afterTodo,rel,agree⟩ := stores_prefix a c (loopBody clearLoop) rest ctx.current.2.1 ctx.current.1
    todo (agrees_of_inputs envInputs) (clear_body_exec a c.state i (by have := stack.2.1; omega))
  have effect := store_effect a c t _ ctx.current.2.1 walked.callers rel
    (by simp [LaserFragment.fn_935,paramNames,clearProtected,tabProtected])
    (clear_model_bytes a c.state i (levels_region_properties ctx.current.1).1 (by have := stack.2.1; omega))
  have path := walked.path (effect.weaken (level_range_root a i (by have := stack.2.1; omega)))
  have stateInputs := store_inputs rel (current_state_count ctx.current)
    (by simp [clearProtected,tabProtected,LexState.values,LexState.names])
  have afterCtx := ctx.level_move path effect (level_range_contains (by have := stack.2.1; omega)) stateInputs
    (carry_store_relation rel (by simp [carryNames,clearProtected,tabProtected]))
  have values (j : Nat) (bound : j < count) : levelIndent t a.scratch j = levelIndent c a.scratch j := by
    change (t.state.mem.readLE (a.scratch+BitVec.ofNat 64 (16*j)) 8).toNat = _
    rw [rel.2.2.1]
    exact clear_model_indent a c i j (levels_region_properties ctx.current.1).1 (by have := stack.2.1; omega)
      (by have := stack.2.1; omega)
  have afterRange : Inputs t (clearRangeCode.inputs (i+1) count) := by
    have startEnd : Inputs c [("$rangeStart248",u64 0),("$rangeEnd249",u64 count)] := by
      intro nv member
      exact range nv (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> simp [clearRangeCode,RangeCode.inputs])
    have moved := store_inputs rel startEnd (by simp [clearProtected])
    intro nv member
    simp only [clearRangeCode,RangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact agree _ _ (by simp [clearAfterEnv,Symbolic.read,Option.toExcept])
    · exact moved _ (by simp)
    · exact moved _ (by simp)
  exact ⟨t,path,afterTodo,afterCtx,stack_same_indents stack effect.2.2.2.2.2.1 values,
    store_inputs rel held (by simp [indentHeld,clearProtected]),afterRange,rel.2.2.1,rel.2.2.2.1⟩

#print axioms clear_body_exact
end S6.LexSpans
