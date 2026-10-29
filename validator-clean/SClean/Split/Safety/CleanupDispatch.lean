import SClean.Split.Safety.CleanupOrdinaryRow
import SClean.Split.Safety.CleanupMemoryDispatch
import SClean.Split.Safety.CleanupSymbolicControl
import SClean.Split.Safety.CleanupSymbolicAdr

/-!
[inferred] Every successful reached row of the frozen local table has a
semantic case below. This dispatcher uses actual source safety and scope,
and independently closed ordinary-region and guarded-pool provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exhaust the actual cleanup row forms for target safety.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal

theorem cleanup_dispatch (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (result : Symbolic.Pair) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target)
    (facts : AccessFacts run (context.block.start+offset) source) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (reached : tablePrefix context.block offset = some before)
    (checked : Symbolic.step (context.block.start+offset) (sourceDemand context offset).out (Position.source (context.block.start+offset))
      (targetOption (context.block.start+offset)) (Tables.interpret before) = some result)
    (afterEq : after = Tables.reify (Tables.keys context.block) result)
    (primitive : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      (Position.source (context.block.start+offset)) source)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source (context.block.start+offset)) source.machine, AccessAllowed source event) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  have stable := cleanup_prefix_stable context.block offset (by omega) before reached
  have ordinary : Symbolic.pairedOrdinary (Position.source index) (targetOption index) (Tables.interpret before) = some result →
      CleanupRowResult run context offset after source target := by
    intro accepted
    exact cleanup_ordinary_row run context offset bound before after result source target heap control environment related bases accepted afterEq sourceSafe
  generalize actual : Position.source (context.block.start+offset) = instruction at checked
  cases instruction with
  | branch link displacement =>
    cases link with
    | false =>
      exact cleanup_control_dispatch run context offset bound before after result source target heap control environment related bases
        _ actual (.branch displacement) checked afterEq
    | true => exact cleanup_symbolic_call run context offset bound before after result source target heap control environment related bases stable displacement actual checked afterEq
  | branchCond condition displacement =>
    exact cleanup_control_dispatch run context offset bound before after result source target heap control environment related bases
      _ actual (.condition condition displacement) checked afterEq
  | compareBranch width nonzero register displacement =>
    exact cleanup_control_dispatch run context offset bound before after result source target heap control environment related bases
      _ actual (.compare width nonzero register displacement) checked afterEq
  | testBranch nonzero register bit displacement =>
    exact cleanup_control_dispatch run context offset bound before after result source target heap control environment related bases
      _ actual (.test nonzero register bit displacement) checked afterEq
  | branchReg register returned =>
    have sourceForm := guard_predecessor_row index (cleanup_instruction_bounds context offset bound)
    change guardPredecessorRow (context.block.start+offset) = true at sourceForm
    unfold guardPredecessorRow at sourceForm
    rw [actual] at sourceForm
    have shape : register = 30 ∧ returned = true := of_decide_eq_true sourceForm
    rcases shape with ⟨rfl,rfl⟩
    exact cleanup_control_dispatch run context offset bound before after result source target heap control environment related bases
      _ actual .returned checked afterEq
  | adr page destination displacement =>
    cases page with
    | false =>
      exact cleanup_symbolic_adr run context offset bound before after result source target heap control environment related bases
        destination displacement actual checked afterEq sourceSafe
    | true => apply ordinary; change Symbolic.pairedOrdinary (Position.source (context.block.start+offset)) _ _ = _; rw [actual]; exact checked
  | memory load size rt rn address =>
    cases address with
    | offset displacement =>
      by_cases direct : rn = 6
      · apply ordinary
        change Symbolic.pairedOrdinary (Position.source (context.block.start+offset)) _ _ = _
        rw [actual]
        simpa only [Symbolic.step,if_pos direct] using checked
      · have sourceForm := source_origin_form index (cleanup_instruction_bounds context offset bound)
        change sourceOriginForm (Position.source (context.block.start+offset)) = true at sourceForm
        rw [actual] at sourceForm
        simp only [sourceOriginForm,Bool.and_eq_true] at sourceForm
        have bounds : rt.toNat < 31 ∧ rn.toNat < 31 ∧ size ≠ .q := of_decide_eq_true sourceForm.2.1
        have ordinaryRaw := sourceForm.2.2
        rw [if_neg direct] at ordinaryRaw
        have nonlink : rt ≠ 30 := of_decide_eq_true ordinaryRaw
        have operandBound : rt.toNat < 31 := bounds.1
        have baseBound : rn.toNat < 31 := bounds.2.1
        have rtEq := SPromote.PrivateForm.register rt operandBound
        have rnEq := SPromote.PrivateForm.register rn baseBound
        let operand : Fin 31 := ⟨rt.toNat,operandBound⟩
        let base : Fin 31 := ⟨rn.toNat,baseBound⟩
        have nonframe : base.val ≠ 6 := by
          intro equal
          apply direct
          apply BitVec.eq_of_toNat_eq
          exact equal
        have ordinaryValue : operand.val ≠ 30 := by
          intro equal
          apply nonlink
          apply BitVec.eq_of_toNat_eq
          exact equal
        rw [rtEq,rnEq] at actual checked
        exact cleanup_memory_dispatch run context offset bound before after result source target heap control facts environment related bases reached
          load size operand base displacement bounds.2.2 actual nonframe ordinaryValue checked afterEq primitive sourceSafe
    | _ => apply ordinary; change Symbolic.pairedOrdinary (Position.source (context.block.start+offset)) _ _ = _; rw [actual]; exact checked
  | _ => apply ordinary; change Symbolic.pairedOrdinary (Position.source (context.block.start+offset)) _ _ = _; rw [actual]; exact checked

end SClean.Split.Safety
