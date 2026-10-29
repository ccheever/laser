import S6.LexSpans.LineScan
import Validator.Showcase.LexerCore.RootIndentScan.Finish

/-!
[inferred] Classification resets operate on the actual State field order.
The following source conditional either composes the real scan call or skips
it for the indentation refusal, preserving the full source line boundary.
-- @ref LLP 0002.003.001#8-the-s6-pilot — common post-indentation source/IR continuation.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def scanSourceCondition : Surface.Expr := .binary .eq (.var "refusal") (.num .u32 0)
def finishSource : List Surface.Stmt := clearSource ++ [.branch scanSourceCondition [scanSourceAssignment] []]

theorem finish_indentation_joint (a : EntryInput) (normal : Joint.Normal scanLineFn scanLine ScanLineEntry) (c : Config) (l : Line)
    (s : LexState) (count savedDepth code : Nat)
    (ctx : LineContext a c l s count savedDepth)
    (source : LineSource a c scope l s count savedDepth code 1)
    (stack : IndentStack a c a.scratch count l.pos)
    (balance : Balances s l.header.count count l.pos)
    (codeCases : code = 0 ∨ code = 2)
    (codeInputs : Inputs c [("refusal@6753",u32 code),("bad_col@6782",u32 1)])
    (todo : c.todo = afterIndentTasks (marker l.header.s.base a.n)) :
    ∃ t after refusal badCol final, Path a c t ∧ ScannedReady a t l after count savedDepth refusal badCol ∧
      LineSource a t final l after count savedDepth refusal badCol ∧
      ScanLine.Prefix fullLayouts fullProgram finishSource scope .normal final := by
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
  have consumed : Inputs middle [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact newCtx.facts.2.2.2.2.2.2.2.2.2 ("consumed@5293",u64 a.n) (by simp)
  have heap : Joint.Entry.heap middle scope :=
    ⟨effect.1.2.1.trans source.view.heap.1,effect.1.2.2.1.trans source.view.heap.2⟩
  have sourceM := source.clear newCtx.current consumed heap
  have sourcePrefix := clear_source_path source.view.fields source.view.writableState
  have codeBound : code < 2^32 := by rcases codeCases with rfl|rfl <;> decide
  have sourceTest := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var sourceM.refusal)
    (ExprPath.num (k := .u32) (n := 0) (by decide)) codeBound (by decide)
  by_cases clean : code = 0
  · have args : Inputs middle [("$callArgument265",u64 l.finish),("$callArgument266",u64 l.pos),("bad_col@6782",u32 1)] := by
      apply inputs_of_agrees agree2
      simp [clean,finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,finishEnv,Symbolic.read,Option.toExcept]
    let caller := {middle with todo := recoveryTasks l.header.s.base a.n}
    have callerCtx := newCtx.todo (recoveryTasks l.header.s.base a.n)
    have boundary : ScanBoundary a caller l (reset s) count savedDepth :=
      ⟨callerCtx.facts,callerCtx.current,callerCtx.nref,callerCtx.line,callerCtx.base,callerCtx.depth,
        callerCtx.depthBound,newStack,callerCtx.saved,newBalance,rfl,rfl,rfl,args⟩
    obtain ⟨t,after,refusal,badCol,final,checked,tailPath,scanned,finalSource,scanPrefix⟩ :=
      scan_line_source_joint normal boundary
        (by simpa only [clean] using sourceM.with_todo (todo := caller.todo)) rfl
    have start : {caller with todo := .stmt (scanTail scanSite) :: caller.todo} = middle := by
      dsimp [caller]
      apply Split.restore_todo
      simpa only [clean,↓reduceIte] using todo2
    have sourceBody : ScanLine.Prefix fullLayouts fullProgram finishSource scope .normal final :=
      sourcePrefix.append (ScanLine.Prefix.branch (by simpa only [scanSourceCondition,clean,beq_self_eq_true] using sourceTest)
        (by simpa only [ite_true,List.append_nil] using scanPrefix))
    exact ⟨t,after,refusal,badCol,final,path.trans (by simpa only [start] using tailPath),scanned,finalSource,sourceBody⟩
  · have codeTwo : code = 2 := by rcases codeCases with h|h; contradiction; exact h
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
    have sourceBody : ScanLine.Prefix fullLayouts fullProgram finishSource scope .normal (clearScope scope) :=
      sourcePrefix.append (ScanLine.Prefix.branch (by simpa only [scanSourceCondition,show (2 == 0) = false from rfl] using sourceTest) ScanLine.Prefix.nil)
    exact ⟨t,reset s,2,1,clearScope scope,path.trans skipPath,scanned,sourceM.with_todo,sourceBody⟩


#print axioms finish_indentation_joint
end S6.LexSpans
