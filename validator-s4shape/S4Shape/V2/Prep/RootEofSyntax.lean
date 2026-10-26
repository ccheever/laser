import S4Shape.V2.Prep.FlowAfterTarget
import S4Shape.V2.Prep.SourceSyntax

-- @ref LLP 0002.003#118-s4-the-route — isolate the single final EOF emit call outside every root loop and preserve its exact tail certificate.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

 def rootEofTarget : Stmt → Bool
  | .call [] "emit" [.buffer "toks",.value (.local "$callArgument331"),.value (.local "$callArgument332"),
      .value (.local "$callArgument333"),.value (.local "$callArgument334"),.inout _] _ => true
  | _ => false

 def rootEofAfter : Stmt → Bool
  | .assign "$equalityRight321" _ => false
  | stmt => !(rootEofTarget stmt)

 theorem root_eof_tail_certificate : tasksTails rootEofTarget rootEofAfter [.stmt LaserFragment.fn_935.body] = true := by decide +kernel

 theorem root_eof_source_discipline (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c) :
    ScopeInvariant entry.frame entry.todo (FlowTailTasks rootEofTarget rootEofAfter) c := by
  have ready := root_pre_ready pre
  have initial : ScopeInvariant entry.frame entry.todo (FlowTailTasks rootEofTarget rootEofAfter)
      {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} := by
    refine ⟨fun _ => ⟨[.stmt LaserFragment.fn_935.body],rfl,?_,root_eof_tail_certificate⟩,?_⟩
    · simpa [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,loopDepth,loopReturns]
        using And.intro root_returns_certificate (And.intro
          (show flowCalls (fun _ => true) LaserFragment.fn_935.body = true from by decide +kernel) root_scoped_certificate)
    · intro saved member same
      exact False.elim (ready_callers_exclude ready saved member same)
  exact flowTailSyntax_steps (c := {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo})
    (root_oldActivation ready) (Nat.le_refl _) initial reached

#print axioms root_eof_source_discipline
end S4Shape.Callee
