import SClean.Split.Safety.CleanupForms
import SClean.Split.Safety.CleanupLoads
import SClean.Split.Safety.CleanupStore

/-!
[inferred] Ordinary and noncall rows interpret their independently checked
source and target output demands. Reification keeps those demanded meanings.
-- @ref LLP 0002.003#34-producers — compose real row values needed for access addresses.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal
  Position.source Position.target Position.point Position.kept

theorem cleanup_ordinary_values (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (values next : Symbolic.Pair) (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (sourceBase : source.x 6 = frame) (targetBase : target.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live values environment frame source target)
    (checked : Symbolic.pairedOrdinary context.block.source[offset] (context.block.target[offset]?.getD none) values = some next) :
    JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out next environment frame
      (Arm64.exec context.block.source[offset] source) (JointInterpretation.optional (context.block.target[offset]?.getD none) target) := by
  have demands := cleanup_demands context offset bound
  have data := cleanup_data context offset bound
  have forms := cleanup_pure_forms context offset bound
  have slots := cleanup_link_slots context offset bound
  exact JointRows.ordinary (sourceDemand context offset) (targetDemand context offset) (nextTargetDemand context offset)
    _ _ values next environment frame source target sourceBase targetBase nowrap related demands.1 demands.2 data.1 data.2
    slots.1 slots.2 forms.1 forms.2 checked

theorem cleanup_reify_values (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (values : Symbolic.Pair) (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out values environment frame source target) :
    JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out
      (Tables.interpret (Tables.reify (Tables.keys context.block) values)) environment frame source target := by
  have keys := cleanup_out_keys context offset bound
  exact ⟨TableInterpretation.represents (Tables.keys context.block) _ values.source environment frame source related.1 keys.1,
    TableInterpretation.represents (Tables.keys context.block) _ values.target environment frame target related.2 keys.2⟩

theorem cleanup_noncall_values (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (sourceInstruction : Arm64.Instr) (targetInstruction : Option Arm64.Instr)
    (values : Symbolic.Pair) (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (sourceEffects : DemandSound.CheckedEffects sourceRow sourceInstruction)
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow targetInstruction = true)
    (sourceControl : ControlRows.NonCall sourceInstruction)
    (targetControl : ∀ candidate ∈ targetInstruction.toList, ControlRows.NonCall candidate) :
    JointRows.Related sourceRow.out targetRow.out values environment frame
      (Arm64.exec sourceInstruction source) (JointInterpretation.optional targetInstruction target) := by
  refine ⟨ControlRows.noncall sourceRow sourceInstruction sourceControl values.source environment frame source sourceEffects related.1,?_⟩
  cases targetInstruction with
  | none =>
    have carry := (TargetDemandSound.carried_none sourceRow nextDemand targetRow targetDemand).2
    intro q member valid
    exact related.2 q (member.elim (fun present => Or.inl (carry q present)) Or.inr) valid
  | some instruction =>
    obtain ⟨effect,checked⟩ := TargetEffects.checked sourceRow nextDemand targetRow instruction targetDemand
    exact ControlRows.noncall (TargetEffects.row sourceRow targetRow effect) instruction (targetControl instruction (by simp))
      values.target environment frame target checked related.2

theorem cleanup_adr_values (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair) (environment : Environment)
    (frame sourcePool targetPool : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (bases : PoolValues.Bases environment sourcePool targetPool) (destination : Fin 31) (sourceOffset targetOffset : Addr)
    (sourceCarry : ∀ q ∈ sourceRow.out, q ≠ destination.val → q ∈ sourceRow.live)
    (targetCarry : ∀ q ∈ targetRow.out, q ≠ destination.val → q ∈ targetRow.live)
    (sourceAddress : source.pc+sourceOffset = sourcePool) (targetAddress : target.pc+targetOffset = targetPool) :
    JointRows.Related sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 3 0 0),Symbolic.update values.target destination.val (Symbolic.atom 4 0 0)⟩
      environment frame (Arm64.exec (.adr false (Recipe.reg destination) sourceOffset) source)
        (Arm64.exec (.adr false (Recipe.reg destination) targetOffset) target) := by
  constructor
  · apply PartialAssignment.adr (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment frame source destination sourceOffset _ related.1 ?_ ?_
    · intro q member different
      exact member.elim (fun present => Or.inl (sourceCarry q present different)) Or.inr
    · exact bases.source.trans sourceAddress.symm
  · apply PartialAssignment.adr (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target environment frame target destination targetOffset _ related.2 ?_ ?_
    · intro q member different
      exact member.elim (fun present => Or.inl (targetCarry q present different)) Or.inr
    · exact bases.target.trans targetAddress.symm

end SClean.Split.Safety
