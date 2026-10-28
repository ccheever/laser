/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/FrameConditional.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedStatementRows

/-!
[inferred] Exhaustive source statement inversion closes the ordinary next row.
Only frame transfers remain an explicit premise of canonical refinement.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose the exact final source-scope family still open.
-/
namespace SClean.Split.Values.Source
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes.R3 ScopedStatementRows
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem scoped_statements : ∀ (caller : PublicLowering.Caller) ir next source,
    BufferProvenance.ConfigRegions (· ≠ "$image") ir → ConfigNames ir → PublicLowering.Related caller ir source →
    ¬ S4Homes.R3.FrameTransfer ir → Showcase.FragmentV1.step SInline.inlineProgram ir = .next next →
    SafeTransition SInline.inlineProgram caller.sourceInput ir.state next.state →
    ∃ target, PublicLowering.Segment caller source target ∧ PublicLowering.Related caller next target := by

  intro caller ir next s regions names related nonFrame sourceStep safe
  cases todo : ir.todo with
  | nil => exact False.elim (nonFrame (by simp only [FrameTransfer, Simulation.FrameTransfer, todo]))
  | cons task rest =>
    cases task with
    | stmt statement =>
      cases statement with
      | skip =>
        exact fallthrough caller ir next s regions names related nonFrame ⟨.skip, rest, .skip, todo⟩ sourceStep safe
      | assign destination value =>
        exact data caller ir next s regions names related nonFrame
          ⟨_, rest, .assign destination value, todo⟩ sourceStep safe
      | load destination buffer index field check =>
        exact data caller ir next s regions names related nonFrame
          ⟨_, rest, .load destination buffer index field check, todo⟩ sourceStep safe
      | store buffer index field value check =>
        exact data caller ir next s regions names related nonFrame
          ⟨_, rest, .store buffer index field value check, todo⟩ sourceStep safe
      | guard condition site code =>
        exact fallthrough caller ir next s regions names related nonFrame
          ⟨_, rest, .guard condition site code, todo⟩ sourceStep safe
      | fact fact =>
        exact fallthrough caller ir next s regions names related nonFrame ⟨_, rest, .fact fact, todo⟩ sourceStep safe
      | invariant clause =>
        exact fallthrough caller ir next s regions names related nonFrame
          ⟨_, rest, .invariant clause, todo⟩ sourceStep safe
      | checkAccess buffer index fields write check =>
        exact fallthrough caller ir next s regions names related nonFrame
          ⟨_, rest, .checkAccess buffer index fields write check, todo⟩ sourceStep safe
      | seq first second =>
        exact structural caller ir next s regions names related nonFrame (.seq first second rest todo) sourceStep safe
      | ite prep condition yes no =>
        exact structural caller ir next s regions names related nonFrame (.ite prep condition yes no rest todo) sourceStep safe
      | «while» prep condition ann body =>
        exact structural caller ir next s regions names related nonFrame (.while prep condition ann body rest todo) sourceStep safe
      | loadLane destination buffer offset check =>
        exact unsupported caller ir next s regions names related nonFrame
          ⟨_, rest, .load destination buffer offset check, todo⟩ sourceStep safe
      | storeLane buffer offset value check =>
        exact unsupported caller ir next s regions names related nonFrame
          ⟨_, rest, .store buffer offset value check, todo⟩ sourceStep safe
      | call destinations function arguments site =>
        exact False.elim (nonFrame (by simp only [FrameTransfer, Simulation.FrameTransfer, todo]))
      | ret values =>
        exact False.elim (nonFrame (by simp only [FrameTransfer, Simulation.FrameTransfer, todo]))
      | breakLoop =>
        exact jumps caller ir next s regions names related nonFrame ⟨_, rest, .breakLoop, todo⟩ sourceStep safe
      | continueLoop =>
        exact jumps caller ir next s regions names related nonFrame ⟨_, rest, .continueLoop, todo⟩ sourceStep safe
    | branch condition yes no =>
      exact tests caller ir next s regions names related nonFrame (.branch condition yes no rest todo) sourceStep safe
    | loopHead prep condition ann body previous =>
      exact structural caller ir next s regions names related nonFrame
        (.loopHead prep condition ann body previous rest todo) sourceStep safe
    | loopNext prep condition ann body rank =>
      exact structural caller ir next s regions names related nonFrame
        (.loopNext prep condition ann body rank rest todo) sourceStep safe
    | loopBreak ann =>
      exact loop_exit caller ir next s regions names related nonFrame (.breakDone ann rest todo) sourceStep safe
    | loopTest prep condition ann body previous =>
      have same : {ir with todo := .loopTest prep condition ann body previous::rest} = ir := by
        cases ir
        simp_all
      have source := sourceStep
      rw [← same] at source
      rcases Simulation.Statements.loop_test_source SInline.inlineProgram ir next rest prep body condition ann previous source with
        ⟨evaluated, _⟩ | ⟨evaluated, _⟩
      · exact loop_exit caller ir next s regions names related nonFrame
          (.falseTest prep condition ann body previous rest todo evaluated) sourceStep safe
      · exact tests caller ir next s regions names related nonFrame
          (.loopTrue prep condition ann body previous rest todo evaluated) sourceStep safe

def FrameScope : Prop := ∀ (caller : PublicLowering.Caller) ir next source,
  BufferProvenance.ConfigRegions (· ≠ "$image") ir → PublicLowering.Related caller ir source →
  S4Homes.R3.FrameTransfer ir → Showcase.FragmentV1.step SInline.inlineProgram ir = .next next →
  SafeTransition SInline.inlineProgram caller.sourceInput ir.state next.state →
  ∃ target, PublicLowering.Segment caller source target ∧ PublicLowering.Related caller next target

def PublicNext : Prop := ∀ (caller : PublicLowering.Caller) ir next source,
  BufferProvenance.ConfigRegions (· ≠ "$image") ir → ConfigNames ir → PublicLowering.Related caller ir source →
  Showcase.FragmentV1.step SInline.inlineProgram ir = .next next →
  SafeTransition SInline.inlineProgram caller.sourceInput ir.state next.state →
  ∃ target, PublicLowering.Segment caller source target ∧ PublicLowering.Related caller next target

theorem public_next_of_frames (frames : FrameScope) : PublicNext := by
  intro caller ir next source regions names related stepped safe
  by_cases transfer : S4Homes.R3.FrameTransfer ir
  · exact frames caller ir next source regions related transfer stepped safe
  · exact scoped_statements caller ir next source regions names related transfer stepped safe

end SClean.Split.Values.Source
