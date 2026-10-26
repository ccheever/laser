import S4Shape.V2.Prep.RootEmitCurrent
import S4Shape.V2.Prep.SourceSyntax
import Validator.Showcase.LexerCore.RootIndentScan.DedentBody

-- @ref LLP 0002.003#118-s4-the-route — construct the real indentation-pop emit admission from S3's loop context, argument prefix, and remaining range credit.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {l : Line} {s : LexState}
  {count savedDepth i available : Nat}

 theorem root_pop_emit_checkpoint
    (pre : RootPre a entry)
    (reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (ctx : LineContext a c l s count savedDepth)
    (credit : Credit a s.ntok (available-i)) (more : i < available)
    (todo : c.todo = .stmt (loopBody dedentLoop) :: rest) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      EmitSiteFacts .root a entry p (rootWrites a) := by
  have params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ dedentProtected := by
    simp [LaserFragment.fn_935,paramNames,dedentProtected,tabProtected]
  have envInputs : Inputs c [("s@5117.base",u64 s.base)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    exact ctx.current.2.2.2.2.1 _ (by simp [LexState.values])
  obtain ⟨arguments,path,pending,frame,callers,effect,agree⟩ := focus_read_path a c dedentCallRoute
    (loopBody dedentLoop) rest ctx.current.2.1 todo (agrees_of_inputs envInputs)
    (by intro n member; exact List.mem_append_left _ (params n member))
    (level_lengths_sound ctx.current.1)
    (by intro state name idx field j value check mem initialized evaluated fetched; contradiction)
    (dedent_arguments_exec s.base rest)
  have afterCtx := ctx.read_same path effect (by simp [dedentArgsProtected,dedentProtected,tabProtected,LexState.values,LexState.names])
    (by simp [carryNames,dedentArgsProtected,dedentProtected,tabProtected])
  have reads : Inputs arguments [("$callArgument244",u32 8),("$callArgument245",u64 s.base),
      ("$callArgument246",u64 s.base),("$callArgument247",u64 1)] := by
    apply inputs_of_agrees agree
    simp [dedentArgsEnv,CoreRules.Symbolic.read,Option.toExcept]
  have pending' : arguments.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument244"),
      .value (.local "$callArgument245"),.value (.local "$callArgument246"),.value (.local "$callArgument247"),
      .inout (LexState.names "s@5117")] ⟨"lexer.lsr",272,13,[]⟩) :: .stmt dedentIncrement :: rest := by
    simpa only [dedent_call_shape] using pending
  have policy := root_source_policy pre (reached.trans path.steps) (frame.trans same)
  refine ⟨arguments,_,path.steps,frame,effect.1.1,?_⟩
  exact root_emit_facts_from_current policy afterCtx.current credit (by decide) (Nat.le_refl _)
    ctx.current.2.2.2.1.2.2.2.2.1 (by omega) (by simp) (fun _ => by omega) reads pending'

#print axioms root_pop_emit_checkpoint
end S4Shape.Callee
