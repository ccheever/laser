import S4Homes.Attempt
import S4Homes.Recipe.Contracts
import S4Homes.Recipe.Ingress

/-!
[inferred] Unclosed rows are explicit arguments, not admitted theorem bodies.
R3's exhaustive source case split and S4's finite-run/ABI assembly are reused.
-- @ref LLP 0002.003#115-for-ccheever — checkpoint an honest assembly over named rows.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 Showcase.FragmentV1.Lexer FragmentV1Alloc
set_option Elab.async false

structure Rows (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) (image : Image) : Prop where
  expressions : ExpressionCorrect options p image
  callEntry : ExpressionCorrect options p image → R3.CallEntryCorrect p image
  explicitReturn : ExpressionCorrect options p image → R3.ExplicitReturnCorrect p image
  implicitReturn : R3.ImplicitReturnCorrect p image
  returnResume : R3.ReturnResumeCorrect p image
  data : ExpressionCorrect options p image → R3.DataSteps p image
  fallthrough : R3.FallthroughSteps p image
  loopExit : ExpressionCorrect options p image → R3.LoopExitSteps p image
  jumps : R3.JumpSteps p image
  structural : R3.StructuralSteps p image
  tests : ExpressionCorrect options p image → R3.TestSteps p image
  entrySyntax : Nonempty (R4.EntrySyntax p candidate image)
  terminal : ExpressionCorrect options p image → TerminalCorrect p image

theorem next_of_rows (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) (image : Image)
    (rows : Rows options p candidate image) (unsupported : R3.UnsupportedSteps p image) : NextCorrect p image :=
  R3.step_simulates_of_cases p image
    (R3.statement_steps_of_cases p image (rows.data rows.expressions) rows.fallthrough
      (rows.loopExit rows.expressions) rows.jumps rows.structural
      (rows.tests rows.expressions) unsupported)
    (R3.frame_steps_of_cases p image (rows.callEntry rows.expressions) (rows.explicitReturn rows.expressions)
      rows.implicitReturn rows.returnResume)

theorem lexer_refines_of_rows (options : LoweringOptions) (candidate : AllocationCandidate)
    (image : Image) (compiled : (compiler options).compile_with lexerS3 candidate = .ok image)
    (rows : Rows options lexerS3 candidate image) (unsupported : R3.UnsupportedSteps lexerS3 image) :
    Refines lexerS3 image.toArtifact := by
  have placement := ((placementSound options).1 _ _ _ compiled).2.2.2
  have compatible := placement.1
  refine ⟨lexerS3_programContract, compatible, FragmentV1Machine.universal_coverage _ compatible, ?_⟩
  intro a m initial hc he ha
  have canonical := ha.canonical
  generalize hraw : initial.machine = raw at canonical
  subst initial
  have rawContract := Validator.S3.input_contract_of_regions a m raw.mem hc he.1
  have rawEntry : MachineEntry lexerS3 image.machine.mem image.machine.initialized
      image.machine.reg a raw.mem (FragmentV1Machine.lift lexerS3 a raw) :=
    ⟨by intros; rfl, he.2⟩
  obtain ⟨ir, fuel, result, observation, start, run, observed, safe, immutable⟩ :=
    Validator.S3.source_completion a m hc
  have canonicalIR := RootSplit.Init.entry_config start
  subst ir
  obtain ⟨_, body, hpfx, related⟩ := ingress_of_syntax options lexerS3 candidate image compiled
    rows.entrySyntax a raw _ rawContract rawEntry ha
    (Validator.S3.entry_start a raw.mem)
  have related' := with_memory lexerS3 image a _ body m related
    (fun r hr _ addr inside => he.1 r hr addr inside)
  have completion := (finite_run lexerS3 image placement
    (next_of_rows options lexerS3 candidate image rows unsupported) (rows.terminal rows.expressions)
    a fuel _ body observation
    related' (run ▸ observed) safe).prepend hpfx
  refine ⟨_, start, refinesAt_of_raw_completion lexerS3 image a _ raw fuel result
    observation ha run observed safe immutable completion, ?_⟩
  exact fun n final hrun hexit => completed_run_abi lexerS3 image a raw observation
    completion n final hrun hexit

#print axioms next_of_rows
#print axioms lexer_refines_of_rows
end Validator.Lower.FragmentV1.S4Homes.Recipe
