import S4Shape.V2.Prep.RootNormalDedentCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover the complete frozen pop/dedent branch and its original scan resource boundary.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false

theorem root_pop_dedent_covered (a : EntryInput) (helpers : HelperSummaries a) (scan : scan_line_contract a)
    (c : Config) (l : Line) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry c) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (flat : s.depth = 0) (tab : l.tab = false)
    (smaller : l.pos-s.base < levelIndent c a.scratch (l.header.count-1)) :
    ∃ t after count refusal badCol, Path a c t ∧ ScannedReady a t l after count savedDepth refusal badCol ∧ RootCoveredPath a entry c t := by
  obtain ⟨poppedConfig,kept,popped,flag,popPath,popReady,popCov⟩ := root_pop_prepare_covered a c l s savedDepth ready flat tab smaller
  have routeInputs : Inputs poppedConfig (afterPopEnv kept popped (l.pos-s.base) flag) := by
    intro nv member
    simp only [afterPopEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl <;> exact popReady.inputs _ (by simp [popTestEnv])
  have poppedBound : popped ≤ 5793 := by have := popReady.conserved; have := popReady.oldStack.2.1; omega
  obtain ⟨env,exec⟩ := pop_routing_exec kept popped (l.pos-s.base)
    (levelIndent poppedConfig a.scratch (kept-1)) flag (afterIndentTasks (marker l.header.s.base a.n))
    popReady.stack.1 popReady.stack.2.1 poppedBound (changed_indent_bound ready) (BitVec.isLt _)
  obtain ⟨routed,routePath,routeTodo,routeFrame,routeCallers,routeEffect,routeAgree⟩ := focus_read_path a poppedConfig
    (if exception popped (l.pos-s.base) (levelIndent poppedConfig a.scratch (kept-1)) flag then .yes .here else .no .here)
    afterPop (afterIndentTasks (marker l.header.s.base a.n)) popReady.ctx.current.2.1 popReady.todo
    (agrees_of_inputs routeInputs)
    (by simp [LaserFragment.fn_935,paramNames,routeProtected,admitProtected,tabProtected])
    (level_lengths_sound popReady.ctx.current.1)
    (top_fetch_sound a poppedConfig kept l.pos (levelIndent poppedConfig a.scratch (kept-1)) popReady.ctx.current.1 popReady.stack rfl) exec
  have ctx := popReady.ctx.read_same routePath routeEffect
    (by simp [routeProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,routeProtected,admitProtected,tabProtected])
  have stack := read_stack_move routeEffect popReady.stack
  have oldStack := read_stack_move routeEffect popReady.oldStack
  have held := read_inputs routeEffect routeFrame popReady.held
    (by simp [indentHeld,routeProtected,admitProtected,tabProtected])
  have memory : routed.state.mem = poppedConfig.state.mem := routeEffect.1.2.1
  have ledger := ready.2.2.2.2.2.2.2.2.1
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
  have routeCov : RootCoveredPath a entry poppedConfig routed := root_covered_of_no_allocation routePath routeEffect.1.1
  have prefixCov := popCov.trans routeCov
  by_cases special : exception popped (l.pos-s.base) (levelIndent poppedConfig a.scratch (kept-1)) flag
  · rcases special with ⟨one,larger,attributeFlag⟩
    have keptPlus : kept+1 = l.header.count := by have := popReady.conserved; omega
    have old : IndentStack a routed a.scratch (kept+1) s.base := by rw [keptPlus]; exact oldStack
    have largerRouted : levelIndent routed a.scratch (kept-1) < l.pos-s.base := by
      simpa only [levelIndent,memory] using larger
    have smallerRouted : l.pos-s.base < levelIndent routed a.scratch kept := by
      have oldSmaller := popReady.smaller
      rw [← keptPlus,Nat.add_sub_cancel] at oldSmaller
      simpa only [levelIndent,memory] using oldSmaller
    have selected : exception popped (l.pos-s.base) (levelIndent poppedConfig a.scratch (kept-1)) flag := ⟨one,larger,attributeFlag⟩
    obtain ⟨reinserted,reinsertPath,reinsertTodo,reinsertCtx,reinsertStack,reinsertHeld,reinsertCov⟩ := root_reinsert_covered a routed l s kept
      savedDepth (afterIndentTasks (marker l.header.s.base a.n)) ctx old stack.1 largerRouted smallerRouted held
      (by simpa only [selected,↓reduceIte] using routeTodo)
    have balance : Balances s l.header.count (kept+1) l.pos := by
      rw [keptPlus]
      exact balances_unchanged a s l.header.count l.pos ledger basePos
    have codes : Inputs reinserted [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
      intro nv member
      exact reinsertHeld nv (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> simp [indentHeld])
    obtain ⟨t,after,refusal,badCol,finishPath,scanned,finishCov⟩ := root_finish_indentation_covered a scan reinserted l s pre
      (source.after (prefixCov.trans reinsertCov)) (kept+1) savedDepth
      0 reinsertCtx reinsertStack balance (Or.inl rfl) codes reinsertTodo
    exact ⟨t,after,kept+1,refusal,badCol,popPath.trans (routePath.trans (reinsertPath.trans finishPath)),scanned,prefixCov.trans (reinsertCov.trans finishCov)⟩
  · have poppedInput : Inputs routed [("popped@7117",u64 popped)] := by
      have before : Inputs poppedConfig [("popped@7117",u64 popped)] := by
        intro nv member; simp only [List.mem_singleton] at member; subst nv
        exact popReady.inputs _ (by simp [popTestEnv])
      exact read_inputs routeEffect routeFrame before (by simp [routeProtected])
    have fewer : popped < l.header.count := by have := popReady.conserved; have := stack.1; omega
    have keptEq : l.header.count-popped = kept := by have := popReady.conserved; omega
    have balance : Balances (emittedBy s popped) l.header.count kept l.pos := by
      simpa only [emittedBy,keptEq] using balances_pop a s l.header.count popped l.pos ledger basePos fewer flat
    have credit : Credit a s.ntok popped := by
      have paid := ledger.1.2.1
      have baseBound := ctx.current.2.2.2.1.2.2.2.2.1
      exact ⟨by omega,ledger.1.2.2.2.2⟩
    obtain ⟨t,after,refusal,badCol,dedentPath,scanned,dedentCov⟩ := root_normal_dedent_covered a helpers scan routed l s pre
      (source.after prefixCov) kept savedDepth popped
      ctx stack held poppedInput credit poppedBound balance (by simpa only [special,↓reduceIte] using routeTodo)
    exact ⟨t,after,kept,refusal,badCol,popPath.trans (routePath.trans dedentPath),scanned,prefixCov.trans dedentCov⟩


#print axioms root_pop_dedent_covered
end S4Shape.Callee
