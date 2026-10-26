import S4Shape.V2.Prep.RootScanBoundary
import Validator.Showcase.LexerCore.RootIndentScan.Finish

-- @ref LLP 0002.003#118-s4-the-route — construct scan_line admission after the actual source resets and clean-refusal test, using S3's indentation ledger.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {l : Line} {s : LexState}
  {count savedDepth : Nat}

 theorem root_scan_checkpoint
    (pre : RootPre a entry)
    (reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (ctx : LineContext a c l s count savedDepth)
    (stack : IndentStack a c a.scratch count l.pos)
    (balance : Balances s l.header.count count l.pos)
    (codeInputs : Inputs c [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todo : c.todo = afterIndentTasks suffix) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      ScanSiteFacts a entry p := by
  have envInputs : Inputs c (finishEnv s count l.finish l.pos 0) := by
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
  obtain ⟨first,p1,todo1,frame1,callers1,effect1,agree1⟩ := scalar_path a c seenReset
    (.stmt (right afterSnapshot) :: suffix) ctx.current.2.1 todo (agrees_of_inputs envInputs) protectedNames
    (seen_reset_exec s count l.finish l.pos 0)
  have live1 := Split.live_after ctx.current.2.1 p1.effect
  have buffers1 : RootBuffers a first :=
    ⟨context_of_same_bytes ctx.current.1.1 frame1 effect1.2.1 effect1.2.2.1,by simpa only [frame1] using ctx.current.1.2⟩
  obtain ⟨middle,p2,todo2,frame2,callers2,effect2,agree2⟩ := focus_read_path a first
    finishScanRoute (right afterSnapshot) suffix live1 todo1 agree1 protectedNames (level_lengths_sound buffers1)
    (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (finish_scan_exec s count l.finish l.pos suffix)
  have prefix_ := p1.trans p2
  have frame : middle.frame = c.frame := frame2.trans frame1
  have effect : CoreRules.ReadEffect finishProtected c.frame c.state middle.state :=
    (CoreRules.ReadEffect.localUpdate effect1).trans (by simpa only [frame1] using effect2)
  have inputs : Inputs middle ((reset s).values "s@5117" ++ [("count@5214",u64 count)]) := by
    apply inputs_of_agrees agree2
    simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,finishEnv,reset,LexState.values,CoreRules.Symbolic.read,Option.toExcept]
  have newCtx := ctx.read_move prefix_ effect (reset_bounded ctx.current.2.2.2.1) inputs rfl rfl rfl rfl rfl
    (by simp [carryNames,finishProtected,tabProtected])
  have newStack := read_stack_move effect stack
  have arguments : Inputs middle [("$callArgument265",u64 l.finish),("$callArgument266",u64 l.pos),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees agree2
    simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,finishEnv,CoreRules.Symbolic.read,Option.toExcept]
  have last := source_seq_step todo2
  let target := {middle with todo := .stmt (scanStatement scanSite) :: .stmt refusalCopy :: .stmt recovery :: .stmt RootSplit.advance :: suffix}
  have path := prefix_.steps.trans (Steps.single last)
  have boundary : ScanBoundary a target l (reset s) count savedDepth :=
    ⟨newCtx.facts,(newCtx.todo target.todo).current,newCtx.nref,newCtx.line,newCtx.base,newCtx.depth,
      newCtx.depthBound,newStack,newCtx.saved,⟨balance.live,balance.reserve,balance.restored⟩,rfl,rfl,rfl,arguments⟩
  refine ⟨target,_,path,frame,effect.1.1,?_⟩
  exact scan_site_facts_of_boundary pre (reached.trans path) (frame.trans same) boundary rfl

#print axioms root_scan_checkpoint
end S4Shape.Callee
