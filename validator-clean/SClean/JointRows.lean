import SClean.DemandedOrdinary
import SClean.TargetEffects
import SClean.StepStability

/-!
[inferred] The two-sided ordinary row is an actual ISA execution theorem.
Source and target use their independently checked demands; an erased target
instruction carries its output demand without executing. No fresh valuation
is needed for ordinary instructions.
-- @ref LLP 0002.003#34-producers — compose live-only ordinary forwarding under one interpretation environment.
-/
namespace SClean.JointRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Related (sourceLive targetLive : List Nat) (values : Symbolic.Pair) (environment : Environment) (frame : Addr)
    (source target : Arm64.State) : Prop :=
  Represents (fun q => q ∈ sourceLive ∨ q = 33) values.source environment frame source ∧
  Represents (fun q => q ∈ targetLive ∨ q = 33) values.target environment frame target

theorem optional (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (instruction : Option Instr) (values next : Nat → Term) (environment : Environment) (frame : Addr) (target : Arm64.State)
    (frameBase : target.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (holds : Represents (fun q => q ∈ targetRow.live ∨ q = 33) values environment frame target)
    (demand : TargetDemand.rowCheck sourceRow nextDemand targetRow instruction = true)
    (data : targetRow.out.all DataDemand.data = true)
    (linkForm : ∀ candidate ∈ instruction.toList, ∀ load offset,
      candidate = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (form : ∀ candidate ∈ instruction.toList, PureForms.check candidate = true)
    (checked : Symbolic.optional instruction values = some next) :
    Represents (fun q => q ∈ targetRow.out ∨ q = 33) next environment frame (JointInterpretation.optional instruction target) := by
  cases instruction with
  | none =>
    cases checked
    have carry := (TargetDemandSound.carried_none sourceRow nextDemand targetRow demand).2
    intro q member allowed
    exact holds q (member.elim (fun present => Or.inl (carry q present)) Or.inr) allowed
  | some instruction =>
    obtain ⟨effect,effects⟩ := TargetEffects.checked sourceRow nextDemand targetRow instruction demand
    exact DemandedOrdinary.interpret (TargetEffects.row sourceRow targetRow effect) instruction values next environment frame target frameBase nowrap holds effects data
      (linkForm instruction (by simp)) (form instruction (by simp)) checked

theorem ordinary (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (sourceInstruction : Instr) (targetInstruction : Option Instr) (values next : Symbolic.Pair)
    (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (sourceBase : source.x 6 = frame) (targetBase : target.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Related sourceRow.live targetRow.live values environment frame source target)
    (sourceDemand : Demand.rowCheck sourceRow sourceInstruction = true)
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow targetInstruction = true)
    (sourceData : sourceRow.out.all DataDemand.data = true) (targetData : targetRow.out.all DataDemand.data = true)
    (sourceLinks : ∀ load offset, sourceInstruction = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (targetLinks : ∀ candidate ∈ targetInstruction.toList, ∀ load offset,
      candidate = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (sourceForm : PureForms.check sourceInstruction = true)
    (targetForm : ∀ candidate ∈ targetInstruction.toList, PureForms.check candidate = true)
    (checked : Symbolic.pairedOrdinary sourceInstruction targetInstruction values = some next) :
    Related sourceRow.out targetRow.out next environment frame (Arm64.exec sourceInstruction source) (JointInterpretation.optional targetInstruction target) := by
  unfold Symbolic.pairedOrdinary at checked
  cases left : Symbolic.ordinary sourceInstruction values.source with
  | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
  | some leftValues =>
    cases right : Symbolic.optional targetInstruction values.target with
    | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
    | some rightValues =>
      simp only [left,right,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      subst next
      exact ⟨DemandedOrdinary.interpret sourceRow sourceInstruction values.source leftValues environment frame source sourceBase nowrap related.1
        (DemandSound.valid sourceRow sourceInstruction sourceDemand).checked sourceData sourceLinks sourceForm left,
        optional sourceRow targetRow nextDemand targetInstruction values.target rightValues environment frame target targetBase nowrap related.2 targetDemand targetData targetLinks targetForm right⟩

#print axioms ordinary
end SClean.JointRows
