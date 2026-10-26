import S4Shape.V2.RootJoint.PushEmit

-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen final reset and scan admission after refused indentation arms.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem refused_finish_source (a : EntryInput) (c : Config) (l : Line) (s : LexState) (count savedDepth code : Nat) (codeTwo : code=2)
    (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (balance : Balances s l.header.count count l.pos)
    (codeInputs : Inputs c [("refusal@6753",u32 code),("bad_col@6782",u32 1)])
    (todo : c.todo = afterIndentTasks (marker l.header.s.base a.n)) :
    ∃ t, Path a c t ∧ t.frame=c.frame ∧ t.callers=c.callers ∧
      ReadEffect finishProtected c.frame c.state t.state ∧ Agrees t.frame t.state (finishPrepEnv s count l.finish l.pos 2) ∧
      ScannedReady a t l (reset s) count savedDepth 2 1 := by
  have codeCases : code=0 ∨ code=2 := Or.inr codeTwo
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
  obtain ⟨first,p1,todo1,frame1,callers1,effect1,agree1⟩ := IndentScan.scalar_path a c seenReset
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
  have effect : ReadEffect finishProtected c.frame c.state middle.state :=
    (ReadEffect.localUpdate effect1).trans (by simpa only [frame1] using effect2)
  have inputs : Inputs middle ((reset s).values "s@5117" ++ [("count@5214",u64 count)]) := by
    apply inputs_of_agrees agree2
    rcases codeCases with rfl|rfl <;>
      simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,finishEnv,reset,LexState.values,Symbolic.read,Option.toExcept]
  have newCtx := ctx.read_move path effect (reset_bounded ctx.current.2.2.2.1) inputs rfl rfl rfl rfl rfl
    (by simp [carryNames,finishProtected,tabProtected])
  have newStack := read_stack_move effect stack
  have newBalance : Balances (reset s) l.header.count count l.pos := ⟨balance.live,balance.reserve,balance.restored⟩
  subst code
  let t := {middle with todo := recoveryTasks l.header.s.base a.n}
  have skipPath : Path a middle t := Split.Path.todoStep a newCtx.current.2.1 (by
    simp only [step,perform,todo2,show (2:Nat) ≠ 0 by decide,↓reduceIte,performStmt,Pure.pure,Except.pure])
  have finalCtx := newCtx.todo (recoveryTasks l.header.s.base a.n)
  have codeReads : Inputs t [("refusal@6753",u32 2),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees agree2
    simp [finishPrepEnv,finishFlagsEnv,seenResetEnv,finishEnv,Symbolic.read,Option.toExcept]
  have scanned := skipped_scan_ready a t l (reset s) count savedDepth 2 1 finalCtx.facts finalCtx.current
    finalCtx.nref finalCtx.line finalCtx.base finalCtx.depth newStack finalCtx.saved newBalance
    rfl rfl rfl (by omega) (by omega) (by omega)
    (by have := finalCtx.facts.2.2.2.1; have := finalCtx.facts.2.2.1; rw [finalCtx.base]; omega) codeReads rfl
  exact ⟨t,path.trans skipPath,frame,callers2.trans callers1,effect,
    by simpa only [show (2:Nat) ≠ 0 by decide,↓reduceIte] using agree2,scanned⟩

#print axioms refused_finish_source
end S4Shape.V2.RootJoint.Indentation
