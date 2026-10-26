import S4Shape.V2.Prep.RootIndentEmitCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover the complete charged push, structural emit and scan continuation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false

theorem root_push_step_covered (a : EntryInput) (helpers : HelperSummaries a) (scan : scan_line_contract a)
    (c : Config) (l : Line) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry c) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (flat : s.depth = 0) (tab : l.tab = false)
    (larger : levelIndent c a.scratch (l.header.count-1) < l.pos-s.base) :
    ∃ t after refusal badCol, Path a c t ∧
      ScannedReady a t l after (l.header.count+1) savedDepth refusal badCol ∧ RootCoveredPath a entry c t := by
  have ctx := context_of_ready ready
  have oldStack := ready.2.2.2.2.2.2.2.1
  have ledger := ready.2.2.2.2.2.2.2.2.1
  have indent64 := changed_indent_bound ready
  have protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ admitProtected := by
    simp [LaserFragment.fn_935,paramNames,admitProtected,tabProtected]
  obtain ⟨admitted,admitPath,admitTodo,admitFrame,admitCallers,admitEffect,admitAgree⟩ := focus_read_path a c pushRoute
    afterSnapshot (marker l.header.s.base a.n) ctx.current.2.1 ready.2.2.2.2.2.2.2.2.2.2.2
    (agrees_of_inputs (changed_admission_inputs ready tab)) protectedNames (level_lengths_sound ctx.current.1)
    (top_fetch_sound a c l.header.count s.base (levelIndent c a.scratch (l.header.count-1)) ctx.current.1 oldStack rfl)
    (push_admission_exec s l.header.count (l.pos-s.base) (levelIndent c a.scratch (l.header.count-1))
      l.finish l.pos (marker l.header.s.base a.n) flat oldStack.1 oldStack.2.1 indent64 (BitVec.isLt _) larger)
  have admittedCtx := changed_read_context ready admitPath admitEffect
  have admittedStack := read_stack_move admitEffect oldStack
  have sameLevel : levelIndent admitted a.scratch = levelIndent c a.scratch := by
    have memory : admitted.state.mem = c.state.mem := admitEffect.1.2.1
    funext i; simp only [levelIndent,memory]
  have admittedLarger : levelIndent admitted a.scratch (l.header.count-1) < l.pos-s.base := by rw [sameLevel]; exact larger
  have maxInput : a.n ≤ 16777214 := ctx.current.1.1.1.1
  have posBound : l.pos ≤ a.n := by
    have := ctx.facts.2.2.2.1; have := ctx.facts.2.2.2.2.1; have := ctx.facts.2.2.2.2.2.1; omega
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
  have inside := push_slot_bound a admitted a.scratch l.header.count s.base l.pos admittedStack maxInput basePos posBound admittedLarger
  obtain ⟨stored,storePrefix,storeTodo,storeRel,storeAgree⟩ := focus_stores_prefix a admitted emitRoute pushBranch
    (afterIndentTasks (marker l.header.s.base a.n)) admittedCtx.current.2.1 admittedCtx.current.1 admitTodo admitAgree
    (push_stores_exec a admitted.state s l.header.count (l.pos-s.base) (levelIndent c a.scratch (l.header.count-1))
      l.finish l.pos (afterIndentTasks (marker l.header.s.base a.n)) inside)
  have storeEffect := store_effect a admitted stored _ admittedCtx.current.2.1 storePrefix.callers storeRel
    (by simp [LaserFragment.fn_935,paramNames,pushProtected,admitProtected,tabProtected])
    (push_model_bytes a admitted.state l.header.count (l.pos-s.base) (levels_region_properties admittedCtx.current.1).1 inside)
  have storePath := storePrefix.path (storeEffect.weaken (level_range_root a l.header.count inside))
  have storeInputs : Inputs stored (s.values "s@5117" ++ [("count@5214",u64 (l.header.count+1))]) := by
    apply inputs_of_agrees storeAgree
    simp [pushStoredEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept]
  have storedCtx := admittedCtx.level_move storePath storeEffect (level_range_contains inside) storeInputs
    (carry_store_relation storeRel (by simp [carryNames,pushProtected,admitProtected,tabProtected]))
  have modelStack := put_level_stack a admitted l.header.count s.base l.pos ⟨"lexer.lsr",254,9,[]⟩
    admittedStack maxInput basePos posBound admittedLarger (levels_region_properties admittedCtx.current.1).1
  have memory : stored.state.mem = (putLevel a admitted.state l.header.count (l.pos-s.base) true ⟨"lexer.lsr",254,9,[]⟩).mem := storeRel.2.2.1
  have initialized : stored.state.initialized = (putLevel a admitted.state l.header.count (l.pos-s.base) true ⟨"lexer.lsr",254,9,[]⟩).initialized := storeRel.2.2.2.1
  have storedStack : IndentStack a stored a.scratch (l.header.count+1) l.pos := by
    exact stack_same_bytes memory initialized modelStack
  have arguments : Inputs stored [("$callArgument196",u32 7),("$callArgument197",u64 s.base),
      ("$callArgument198",u64 s.base),("$callArgument199",u64 1)] := by
    apply inputs_of_agrees storeAgree
    simp [pushStoredEnv,CoreRules.Symbolic.read,Option.toExcept]
  have credit : Credit a s.ntok 1 := by
    have paid := ledger.1.2.1
    exact ⟨by have := ctx.current.2.2.2.1.2.2.2.2.1; omega,ledger.1.2.2.2.2⟩
  have admitCov : RootCoveredPath a entry c admitted := root_covered_of_no_allocation admitPath admitEffect.1.1
  have storeCov : RootCoveredPath a entry admitted stored := root_covered_of_no_allocation storePath storeRel.2.1.1
  have prefixCov := admitCov.trans storeCov
  obtain ⟨emitted,emitPath,emitTodo,emittedCurrent,emitCredit,emitEffect,emitReads,emitCov⟩ := root_indent_emit_covered a helpers stored (afterIndentTasks (marker l.header.s.base a.n)) s
    pre (source.after prefixCov)
    (l.header.count+1) 7 s.base s.base 1 1 "$callArgument196" "$callArgument197" "$callArgument198" "$callArgument199"
    ⟨"lexer.lsr",257,9,[]⟩
    storedCtx.current arguments credit (by omega) (Nat.le_refl _) storedCtx.current.2.2.2.1.2.2.2.2.1
    (by omega) (by simp) (by intro _; omega) (by simpa only [push_call_shape] using storeTodo)
  have emittedCtx := storedCtx.token_move emitPath emittedCurrent emitEffect emittedCurrent.2.2.2.1.1
    (fun name member => emitReads name (by simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have emittedStack := token_effect_stack a stored emitted s.ntok (if s.nref = 0 then 1 else 0)
    storedCtx.current.1 emittedCurrent.2.2.2.1.1 emitEffect (levelsRegion a) (levels_region_member a)
    (by intro eq; cases eq) rfl (l.header.count+1) l.pos storedStack
  have balance := balances_push a s l.header.count l.pos ledger oldStack.1 (push_leading oldStack larger) flat
  have storedCode : Inputs stored [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees storeAgree
    simp [pushStoredEnv,pushAdmittedEnv,equalEnv,nestedEnv,CoreRules.Symbolic.read,Option.toExcept]
  have codeInputs : Inputs emitted [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    rw [emitReads nv.1 (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> decide)]
    exact storedCode nv member
  obtain ⟨t,after,refusal,badCol,finishPath,scanned,finishCov⟩ := root_finish_indentation_covered a scan emitted l _ pre
    ((source.after prefixCov).after emitCov) (l.header.count+1)
    savedDepth 0 emittedCtx emittedStack balance (Or.inl rfl) codeInputs emitTodo
  exact ⟨t,after,refusal,badCol,admitPath.trans (storePath.trans (emitPath.trans finishPath)),scanned,
    prefixCov.trans (emitCov.trans finishCov)⟩


#print axioms root_push_step_covered
end S4Shape.Callee
