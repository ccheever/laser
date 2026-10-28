import S6.LexSpans.PopPrepareJoint
import S6.LexSpans.PopRoutingSource
import S6.LexSpans.ReinsertJoint
import S6.LexSpans.NormalDedentJoint
import Validator.Showcase.LexerCore.RootIndentScan.ReinsertPath
import Validator.Showcase.LexerCore.RootIndentScan.NormalDedent

/-!
[inferred] Complete smaller-indentation branch, including the attribute-only
exception and both ordinary dedent/refusal continuations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired smaller-indentation path.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem pop_dedent_source_joint (a : EntryInput) (helpers : Joint.HelpersReady) (scan : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (c : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (source : LineSource a c scope l s l.header.count savedDepth 0 1) (flat : s.depth = 0) (tab : l.tab = false)
    (smaller : l.pos-s.base < levelIndent c a.scratch (l.header.count-1)) :
    ∃ t after count refusal badCol final, Path a c t ∧ ScannedReady a t l after count savedDepth refusal badCol ∧
      LineSource a t final l after count savedDepth refusal badCol ∧
      ScanLine.Prefix fullLayouts fullProgram (indentPopBodySource ++ finishSource) scope .normal final := by
  obtain ⟨poppedConfig,kept,popped,flag,popScope,popPath,popReady,popSource,sourcePop⟩ := pop_prepare_source_joint a c l s savedDepth ready source flat tab smaller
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
  have routedSource := popSource.line.read routeFrame routeCallers (RootPhysical.restrict_read_effect routeEffect
    (by simp [RootPhysical.keep,routeProtected,admitProtected,tabProtected,LexState.names]))
  have sourceTest := pop_exception_source popSource popReady.stack poppedBound (changed_indent_bound ready)
  have ledger := ready.2.2.2.2.2.2.2.2.1
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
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
    obtain ⟨reinserted,reinsertScope,reinsertPath,reinsertTodo,reinsertCtx,reinsertStack,reinsertHeld,reinsertSource,sourceReinsert⟩ := reinsert_source_joint a routed l s kept
      savedDepth (afterIndentTasks (marker l.header.s.base a.n)) ctx routedSource old stack.1 largerRouted smallerRouted held
      (by simpa only [selected,↓reduceIte] using routeTodo)
    have balance : Balances s l.header.count (kept+1) l.pos := by
      rw [keptPlus]
      exact balances_unchanged a s l.header.count l.pos ledger basePos
    have codes : Inputs reinserted [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
      intro nv member
      exact reinsertHeld nv (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> simp [indentHeld])
    obtain ⟨t,after,refusal,badCol,final,finishPath,scanned,finalSource,sourceFinish⟩ := finish_indentation_joint a scan reinserted l s (kept+1) savedDepth
      0 reinsertCtx reinsertSource reinsertStack balance (Or.inl rfl) codes reinsertTodo
    have branch : ScanLine.Prefix fullLayouts fullProgram [popAfterSource] popScope .normal reinsertScope :=
      ScanLine.Prefix.branch (by simpa only [selected,decide_true] using sourceTest)
        (by simpa only [ite_true,List.append_nil] using sourceReinsert)
    have body := sourcePop.append (branch.append sourceFinish)
    exact ⟨t,after,kept+1,refusal,badCol,final,popPath.trans (routePath.trans (reinsertPath.trans finishPath)),scanned,finalSource,
      by simpa only [pop_after_source_shape,List.append_assoc,List.cons_append,List.nil_append] using body⟩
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
    obtain ⟨t,after,refusal,badCol,final,dedentPath,scanned,finalSource,sourceDedent⟩ := normal_dedent_source_joint a helpers scan routed l s kept savedDepth popped
      ctx routedSource popSource.poppedRead stack held poppedInput credit poppedBound balance (by simpa only [special,↓reduceIte] using routeTodo)
    have branchFinish : ScanLine.Prefix fullLayouts fullProgram ([popAfterSource] ++ finishSource) popScope .normal final := by
      intro suffix flow last tail
      apply BodyPath.branch (by simpa only [special,decide_false] using sourceTest)
      simpa only [Bool.false_eq_true,↓reduceIte,List.append_eq,List.nil_append,List.append_assoc] using sourceDedent suffix flow last tail
    have body := sourcePop.append branchFinish
    exact ⟨t,after,kept,refusal,badCol,final,popPath.trans (routePath.trans dedentPath),scanned,finalSource,
      by simpa only [pop_after_source_shape,List.append_assoc,List.cons_append,List.nil_append] using body⟩

#print axioms pop_dedent_source_joint
end S6.LexSpans
