import S4Homes.R3.Contracts
import Validator.Lower.FragmentV1.Simulation.Frames.Source
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource

/-!
[inferred] Exhaustive S4 assembly, with S3 source inversion reused unchanged.
Structural extraction is an explicit row: S3 proved it inside its assembly
using its legacy certificate, which is not a configured S4 premise.
-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — split before attempting serial frame and statement proofs.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1

theorem frame_steps_of_cases (p : Program) (image : Image)
    (entry : CallEntryCorrect p image) (explicit : ExplicitReturnCorrect p image)
    (implicit : ImplicitReturnCorrect p image) (resume : ReturnResumeCorrect p image) :
    FrameSteps p image := by
  intro a ir next s related transfer stepped safe
  cases Simulation.Frames.sourceTransfer p ir next transfer stepped with
  | call destinations callee args site tail todo prepared =>
    exact entry a ir next s destinations callee args site tail related todo prepared safe
  | returned expressions values tail todo evaluated returned =>
    obtain ⟨t, front, ready⟩ := explicit a ir next s expressions values tail
      related todo evaluated returned safe
    obtain ⟨u, suffix, relatedNext⟩ := resume a ir next t ready safe
    exact ⟨u, front.trans suffix, relatedNext⟩
  | implicit todo void returned =>
    obtain ⟨t, front, ready⟩ := implicit a ir next s related todo void returned safe
    obtain ⟨u, suffix, relatedNext⟩ := resume a ir next t ready safe
    exact ⟨u, front.trans suffix, relatedNext⟩

theorem statement_steps_of_cases (p : Program) (image : Image)
    (data : DataSteps p image) (fallthrough : FallthroughSteps p image)
    (loopExit : LoopExitSteps p image) (jumps : JumpSteps p image)
    (structure_ : StructuralSteps p image) (tests : TestSteps p image)
    (unsupported : UnsupportedSteps p image) : StatementSteps p image := by
  intro a ir next s related nonFrame sourceStep safe
  cases todo : ir.todo with
  | nil => exact False.elim (nonFrame (by simp only [FrameTransfer, Simulation.FrameTransfer, todo]))
  | cons task rest =>
    cases task with
    | stmt statement =>
      cases statement with
      | skip =>
        exact fallthrough a ir next s related nonFrame ⟨.skip, rest, .skip, todo⟩ sourceStep safe
      | assign destination value =>
        exact data a ir next s related nonFrame
          ⟨_, rest, .assign destination value, todo⟩ sourceStep safe
      | load destination buffer index field check =>
        exact data a ir next s related nonFrame
          ⟨_, rest, .load destination buffer index field check, todo⟩ sourceStep safe
      | store buffer index field value check =>
        exact data a ir next s related nonFrame
          ⟨_, rest, .store buffer index field value check, todo⟩ sourceStep safe
      | guard condition site code =>
        exact fallthrough a ir next s related nonFrame
          ⟨_, rest, .guard condition site code, todo⟩ sourceStep safe
      | fact fact =>
        exact fallthrough a ir next s related nonFrame ⟨_, rest, .fact fact, todo⟩ sourceStep safe
      | invariant clause =>
        exact fallthrough a ir next s related nonFrame
          ⟨_, rest, .invariant clause, todo⟩ sourceStep safe
      | checkAccess buffer index fields write check =>
        exact fallthrough a ir next s related nonFrame
          ⟨_, rest, .checkAccess buffer index fields write check, todo⟩ sourceStep safe
      | seq first second =>
        exact structure_ a ir next s related nonFrame (.seq first second rest todo) sourceStep safe
      | ite prep condition yes no =>
        exact structure_ a ir next s related nonFrame (.ite prep condition yes no rest todo) sourceStep safe
      | «while» prep condition ann body =>
        exact structure_ a ir next s related nonFrame (.while prep condition ann body rest todo) sourceStep safe
      | loadLane destination buffer offset check =>
        exact unsupported a ir next s related nonFrame
          ⟨_, rest, .load destination buffer offset check, todo⟩ sourceStep safe
      | storeLane buffer offset value check =>
        exact unsupported a ir next s related nonFrame
          ⟨_, rest, .store buffer offset value check, todo⟩ sourceStep safe
      | call destinations function arguments site =>
        exact False.elim (nonFrame (by simp only [FrameTransfer, Simulation.FrameTransfer, todo]))
      | ret values =>
        exact False.elim (nonFrame (by simp only [FrameTransfer, Simulation.FrameTransfer, todo]))
      | breakLoop =>
        exact jumps a ir next s related nonFrame ⟨_, rest, .breakLoop, todo⟩ sourceStep safe
      | continueLoop =>
        exact jumps a ir next s related nonFrame ⟨_, rest, .continueLoop, todo⟩ sourceStep safe
    | branch condition yes no =>
      exact tests a ir next s related nonFrame (.branch condition yes no rest todo) sourceStep safe
    | loopHead prep condition ann body previous =>
      exact structure_ a ir next s related nonFrame
        (.loopHead prep condition ann body previous rest todo) sourceStep safe
    | loopNext prep condition ann body rank =>
      exact structure_ a ir next s related nonFrame
        (.loopNext prep condition ann body rank rest todo) sourceStep safe
    | loopBreak ann =>
      exact loopExit a ir next s related nonFrame (.breakDone ann rest todo) sourceStep safe
    | loopTest prep condition ann body previous =>
      have same : {ir with todo := .loopTest prep condition ann body previous::rest} = ir := by
        cases ir
        simp_all
      have source := sourceStep
      rw [← same] at source
      rcases Simulation.Statements.loop_test_source p ir next rest prep body condition ann previous source with
        ⟨evaluated, _⟩ | ⟨evaluated, _⟩
      · exact loopExit a ir next s related nonFrame
          (.falseTest prep condition ann body previous rest todo evaluated) sourceStep safe
      · exact tests a ir next s related nonFrame
          (.loopTrue prep condition ann body previous rest todo evaluated) sourceStep safe

theorem step_simulates_of_cases (p : Program) (image : Image)
    (statements : StatementSteps p image) (frames : FrameSteps p image) : NextSteps p image := by
  intro a ir next s related stepped safe
  by_cases transfer : FrameTransfer ir
  · exact frames a ir next s related transfer stepped safe
  · exact statements a ir next s related transfer stepped safe

#print axioms frame_steps_of_cases
#print axioms statement_steps_of_cases
#print axioms step_simulates_of_cases
end Validator.Lower.FragmentV1.S4Homes.R3
