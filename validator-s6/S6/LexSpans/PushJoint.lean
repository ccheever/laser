import S6.LexSpans.PushSource
import S6.LexSpans.LineEmit
import Validator.Showcase.LexerCore.RootIndentScan.PushStep

/-!
[inferred] The deeper-indent arm pairs charged Level stores, count increment,
the actual emit_fields call, classification reset and real scan continuation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full push-indentation source/IR path.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem push_source_joint (a : EntryInput) (helpers : Joint.HelpersReady) (normal : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (c : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (source : BeforeIndent a c scope l s savedDepth) (flat : s.depth = 0) (tab : l.tab = false)
    (larger : levelIndent c a.scratch (l.header.count-1) < l.pos-s.base) :
    ∃ t after refusal badCol final, Path a c t ∧
      ScannedReady a t l after (l.header.count+1) savedDepth refusal badCol ∧
      LineSource a t final l after (l.header.count+1) savedDepth refusal badCol ∧
      ScanLine.Prefix fullLayouts fullProgram afterSnapshotSource scope .normal final := by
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
    simp [pushStoredEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,Symbolic.read,Option.toExcept]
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
    simp [pushStoredEnv,Symbolic.read,Option.toExcept]
  have credit : Credit a s.ntok 1 := by
    have paid := ledger.1.2.1
    exact ⟨by have := ctx.current.2.2.2.1.2.2.2.2.1; omega,ledger.1.2.2.2.2⟩
  have admittedSource := source.bind_bad.read admitFrame admitCallers
    (RootPhysical.restrict_read_effect admitEffect (by simp [RootPhysical.keep,admitProtected,tabProtected,LexState.names]))
  have modelHeap := push_stores_shared (a := a) (count := l.header.count) (indent := l.pos-s.base)
    (site := ⟨"lexer.lsr",254,9,[]⟩) admittedSource.view.heap
  have heap : Joint.Entry.heap stored (pushScope a (badScope scope) l.header.count (l.pos-s.base)) :=
    ⟨memory.trans modelHeap.1,initialized.trans modelHeap.2⟩
  have consumed : Inputs stored [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact storedCtx.facts.2.2.2.2.2.2.2.2.2 ("consumed@5293",u64 a.n) (by simp)
  have storedSource := admittedSource.pushed storedCtx.current consumed heap
  let callBase := {stored with todo := afterIndentTasks (marker l.header.s.base a.n)}
  have basePath : ExprPath fullLayouts fullProgram (.field "s" "base") (emitBorrow (pushScope a (badScope scope) l.header.count (l.pos-s.base)))
      (Val.nat .size s.base) (emitBorrow (pushScope a (badScope scope) l.header.count (l.pos-s.base))) :=
    ExprPath.field (state_read (state_emit_borrow storedSource.view.fields) (by rfl))
  obtain ⟨emitted,emitScope,called,emitEffect,emittedSource,emittedStack,emitReads,emitSource,other,loans,readonly⟩ :=
    line_emit_joint helpers (storedSource.with_todo (todo := callBase.todo)) storedStack
      7 s.base s.base 1 1 "$callArgument196" "$callArgument197" "$callArgument198" "$callArgument199"
      ⟨"lexer.lsr",257,9,[]⟩ credit (by omega) (Nat.le_refl _) storedCtx.current.2.2.2.1.2.2.2.2.1
      (by omega) (by simp) (by intro _; omega) arguments
      (ExprPath.num (k := .u32) (n := 7) (by decide)) basePath basePath (ExprPath.num (k := .size) (n := 1) (by decide))
  have calledShape : {stored with todo := .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument196"),
      .value (.local "$callArgument197"),.value (.local "$callArgument198"),.value (.local "$callArgument199"),.inout (LexState.names "s@5117")]
      ⟨"lexer.lsr",257,9,[]⟩)::callBase.todo} = stored := by
    apply Split.restore_todo
    simpa only [push_call_shape] using storeTodo
  have emitPath : Path a stored emitted := by
    simpa only [calledShape] using RootSplit.Structural.path_of_checked called
      (emitEffect.weaken (fun _ wrote => RootSplit.Structural.token_writes_root (by
        have h := credit.1
        have inc : (if s.nref = 0 then 1 else 0) ≤ 1 := by split <;> omega
        omega) wrote))
  have emitTodo : emitted.todo = afterIndentTasks (marker l.header.s.base a.n) := by cases called.segment <;> assumption
  have emittedCurrent := emittedSource.view.ir
  have emittedCtx := storedCtx.token_move emitPath emittedCurrent emitEffect emittedCurrent.2.2.2.1.1
    (fun name member => emitReads name (by simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have balance := balances_push a s l.header.count l.pos ledger oldStack.1 (push_leading oldStack larger) flat
  have storedCode : Inputs stored [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees storeAgree
    simp [pushStoredEnv,pushAdmittedEnv,equalEnv,nestedEnv,Symbolic.read,Option.toExcept]
  have codeInputs : Inputs emitted [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    rw [emitReads nv.1 (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> decide)]
    exact storedCode nv member
  obtain ⟨t,after,refusal,badCol,final,finishPath,scanned,finalSource,sourceFinish⟩ := finish_indentation_joint a normal emitted l _ (l.header.count+1)
    savedDepth 0 emittedCtx emittedSource emittedStack balance (Or.inl rfl) codeInputs emitTodo
  have storesSource := push_stores_source source.bind_bad inside
  have pushBody : ScanLine.Prefix fullLayouts fullProgram indentPushSource (badScope scope) .normal emitScope :=
    storesSource.append emitSource
  have indentation := push_indentation_source source.bind_bad oldStack flat tab larger indent64 pushBody
  have body : ScanLine.Prefix fullLayouts fullProgram afterSnapshotSource scope .normal final :=
    bind_bad_source.append (indentation.append sourceFinish)
  exact ⟨t,after,refusal,badCol,final,admitPath.trans (storePath.trans (emitPath.trans finishPath)),scanned,finalSource,body⟩


#print axioms push_source_joint
end S6.LexSpans
