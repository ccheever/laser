import S4Shape.V2.Prep.RootScanTailCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover the shared indentation resets and actual scan-or-skip continuation from S3's ledger.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false

theorem root_finish_indentation_covered (a : EntryInput) (scan : scan_line_contract a) (c : Config) (l : Line)
    (s : LexState) (pre : RootPre a entry) (source : RootSourceAt entry c) (count savedDepth code : Nat)
    (ctx : LineContext a c l s count savedDepth)
    (stack : IndentStack a c a.scratch count l.pos)
    (balance : Balances s l.header.count count l.pos)
    (codeCases : code = 0 ∨ code = 2)
    (codeInputs : Inputs c [("refusal@6753",u32 code),("bad_col@6782",u32 1)])
    (todo : c.todo = afterIndentTasks (marker l.header.s.base a.n)) :
    ∃ t after refusal badCol, Path a c t ∧ ScannedReady a t l after count savedDepth refusal badCol ∧ RootCoveredPath a entry c t := by
  have envInputs : Inputs c (finishEnv s count l.finish l.pos code) := by
    intro nv member
    simp only [finishEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl|rfl|rfl|rfl|rfl) | member
    · exact ctx.current.2.2.2.2.1 ("count@5214",u64 count) (by simp)
    · exact ctx.facts.2.2.2.2.2.2.2.2.2 ("end@5725",u64 l.finish) (by simp)
    · exact ctx.facts.2.2.2.2.2.2.2.2.2 ("pos@5780",u64 l.pos) (by simp)
    · exact codeInputs _ (by simp)
    · exact codeInputs _ (by simp)
    · exact ctx.current.2.2.2.2.1 nv (List.mem_append_left _ member)
  have protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ finishProtected := by
    simp [LaserFragment.fn_935,paramNames,finishProtected,tabProtected]
  let rest := marker l.header.s.base a.n
  obtain ⟨first,p1,todo1,frame1,callers1,effect1,agree1⟩ := scalar_path a c seenReset
    (.stmt (right afterSnapshot) :: rest) ctx.current.2.1 todo (agrees_of_inputs envInputs) protectedNames
    (seen_reset_exec s count l.finish l.pos code)
  have live1 := Split.live_after ctx.current.2.1 p1.effect
  have buffers1 : RootBuffers a first :=
    ⟨context_of_same_bytes ctx.current.1.1 frame1 effect1.2.1 effect1.2.2.1,by simpa only [frame1] using ctx.current.1.2⟩
  have run : focusRun (focusReadRun finishProtected levelLengths (fun _ _ _ => .error "no reads")) levelLengths
      (if code = 0 then finishScanRoute else finishSkipRoute) (right afterSnapshot) rest
      (seenResetEnv s count l.finish l.pos code,()) =
      .ok (((if code = 0 then finishArgsEnv s count l.finish l.pos else finishPrepEnv s count l.finish l.pos code),()),
        .stmt (if code = 0 then scanTail scanSite else .skip) :: recoveryTasks l.header.s.base a.n) := by
    rcases codeCases with rfl|rfl
    · exact finish_scan_exec s count l.finish l.pos rest
    · exact finish_skip_exec s count l.finish l.pos rest
  obtain ⟨middle,p2,todo2,frame2,callers2,effect2,agree2⟩ := focus_read_path a first
    (if code = 0 then finishScanRoute else finishSkipRoute) (right afterSnapshot) rest live1 todo1 agree1
    protectedNames (level_lengths_sound buffers1) (by intro state name idx field i value check mem initialized evaluated fetched; contradiction) run
  have path := p1.trans p2
  have frame : middle.frame = c.frame := frame2.trans frame1
  have effect : CoreRules.ReadEffect finishProtected c.frame c.state middle.state :=
    (CoreRules.ReadEffect.localUpdate effect1).trans (by simpa only [frame1] using effect2)
  have inputs : Inputs middle ((reset s).values "s@5117" ++ [("count@5214",u64 count)]) := by
    apply inputs_of_agrees agree2
    rcases codeCases with rfl|rfl <;>
      simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,finishEnv,reset,LexState.values,CoreRules.Symbolic.read,Option.toExcept]
  have newCtx := ctx.read_move path effect (reset_bounded ctx.current.2.2.2.1) inputs rfl rfl rfl rfl rfl
    (by simp [carryNames,finishProtected,tabProtected])
  have newStack := read_stack_move effect stack
  have newBalance : Balances (reset s) l.header.count count l.pos := ⟨balance.live,balance.reserve,balance.restored⟩
  have prefixCov : RootCoveredPath a entry c middle := root_covered_of_no_allocation path effect.1.1
  by_cases clean : code = 0
  · have args : Inputs middle [("$callArgument265",u64 l.finish),("$callArgument266",u64 l.pos),("bad_col@6782",u32 1)] := by
      apply inputs_of_agrees agree2
      simp [clean,finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,finishEnv,CoreRules.Symbolic.read,Option.toExcept]
    let caller := {middle with todo := recoveryTasks l.header.s.base a.n}
    have callerCtx := newCtx.todo (recoveryTasks l.header.s.base a.n)
    have boundary : ScanBoundary a caller l (reset s) count savedDepth :=
      ⟨callerCtx.facts,callerCtx.current,callerCtx.nref,callerCtx.line,callerCtx.base,callerCtx.depth,
        callerCtx.depthBound,newStack,callerCtx.saved,newBalance,rfl,rfl,rfl,args⟩
    obtain ⟨t,after,refusal,badCol,checked,tailPath,scanned,tailCov⟩ := root_scan_tail_covered a scan caller l (reset s) scanSite pre
      (by
        have start : {caller with todo := .stmt (scanTail scanSite) :: caller.todo} = middle := by
          dsimp [caller]
          apply Split.restore_todo
          simpa only [clean,ite_true] using todo2
        rw [start]
        exact source.after prefixCov) count savedDepth boundary rfl
    have start : {caller with todo := .stmt (scanTail scanSite) :: caller.todo} = middle := by
      dsimp [caller]
      apply Split.restore_todo
      simpa only [clean,↓reduceIte] using todo2
    exact ⟨t,after,refusal,badCol,path.trans (by simpa only [start] using tailPath),scanned,
      prefixCov.trans (by simpa only [start] using tailCov)⟩
  · have codeTwo : code = 2 := by rcases codeCases with h|h; contradiction; exact h
    subst code
    let t := {middle with todo := recoveryTasks l.header.s.base a.n}
    have skipPath : Path a middle t := Split.Path.todoStep a newCtx.current.2.1 (by
      simp only [step,perform,todo2,show (2:Nat) ≠ 0 by decide,↓reduceIte,performStmt,Pure.pure,Except.pure])
    have finalCtx := newCtx.todo (recoveryTasks l.header.s.base a.n)
    have codeReads : Inputs t [("refusal@6753",u32 2),("bad_col@6782",u32 1)] := by
      apply inputs_of_agrees agree2
      simp [finishPrepEnv,finishFlagsEnv,seenResetEnv,finishEnv,CoreRules.Symbolic.read,Option.toExcept]
    have scanned := skipped_scan_ready a t l (reset s) count savedDepth 2 1 finalCtx.facts finalCtx.current
      finalCtx.nref finalCtx.line finalCtx.base finalCtx.depth newStack finalCtx.saved newBalance
      rfl rfl rfl (by omega) (by omega) (by omega)
      (by have := finalCtx.facts.2.2.2.1; have := finalCtx.facts.2.2.1; rw [finalCtx.base]; omega) codeReads rfl
    exact ⟨t,reset s,2,1,path.trans skipPath,scanned,prefixCov.trans (root_covered_of_no_allocation skipPath rfl)⟩


#print axioms root_finish_indentation_covered
end S4Shape.Callee
