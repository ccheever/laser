import SClean.Split.Control.Invariant
import SClean.ControlSelection
import SClean.ControlRows
import SClean.JointControl
import SClean.TargetEffects

/-!
[inferred] Source and target demand checks supply the real operands needed
by the control-selection lemmas. No equality of dead registers is imposed.
-- @ref LLP 0002.003#34-producers — recover actual branch inputs from independently checked live demands.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal SPromote.Target.bundle bundle

theorem flags_needed (row : Demand.Row) (condition : BitVec 4) (offset : Addr)
    (effects : DemandSound.CheckedEffects row (.branchCond condition offset)) : 32 ∈ row.live := by
  have computed := effects.effect
  change some (SPromote.Static.Effects.mk [32] []) = some ⟨row.uses,row.definitions⟩ at computed
  have uses := congrArg SPromote.Static.Effects.uses (Option.some.inj computed)
  change [32] = row.uses at uses
  exact effects.uses 32 (uses ▸ List.mem_singleton_self 32)

theorem compare_needed (row : Demand.Row) (width : Arm64.Width) (nonzero : Bool) (register : Fin 31) (offset : Addr)
    (ordinary : register.val ≠ 30)
    (effects : DemandSound.CheckedEffects row (.compareBranch width nonzero (Recipe.reg register) offset)) :
    register.val ∈ row.live := by
  have computed := effects.effect
  have registers : SPromote.Static.register (Recipe.reg register) = [register.val] := by
    simp only [SPromote.Static.register,Recipe.reg_toNat,register.isLt,↓reduceIte]
  have raw : SPromote.Static.effects (.compareBranch width nonzero (Recipe.reg register) offset) =
      some (SPromote.Static.Effects.mk [register.val] []) := by
    simp only [SPromote.Static.effects,registers,SPromote.Static.normalize,SPromote.Static.ordered,
      SPromote.Static.insert,Bind.bind,Option.bind,Pure.pure]
  have equal : some (SPromote.Static.Effects.mk [register.val] []) = some ⟨row.uses,row.definitions⟩ := by
    unfold Demand.effects at computed
    rw [raw] at computed
    dsimp only [Bind.bind,Option.bind,Pure.pure] at computed
    have filter : [register.val].filter (fun q => q != 30) = [register.val] := by
      simp only [List.filter_cons,List.filter_nil,bne_iff_ne.mpr ordinary,↓reduceIte]
    change some (SPromote.Static.Effects.mk ([register.val].filter (fun q => q != 30)) []) =
      some (SPromote.Static.Effects.mk row.uses row.definitions) at computed
    rw [filter] at computed
    exact computed
  have uses := congrArg SPromote.Static.Effects.uses (Option.some.inj equal)
  change [register.val] = row.uses at uses
  exact effects.uses register.val (uses ▸ List.mem_singleton_self register.val)

theorem test_needed (row : Demand.Row) (nonzero : Bool) (register : Fin 31) (bit : Nat) (offset : Addr)
    (ordinary : register.val ≠ 30)
    (effects : DemandSound.CheckedEffects row (.testBranch nonzero (Recipe.reg register) bit offset)) :
    register.val ∈ row.live := by
  have computed := effects.effect
  have registers : SPromote.Static.register (Recipe.reg register) = [register.val] := by
    simp only [SPromote.Static.register,Recipe.reg_toNat,register.isLt,↓reduceIte]
  have raw : SPromote.Static.effects (.testBranch nonzero (Recipe.reg register) bit offset) =
      some (SPromote.Static.Effects.mk [register.val] []) := by
    simp only [SPromote.Static.effects,registers,SPromote.Static.normalize,SPromote.Static.ordered,
      SPromote.Static.insert,Bind.bind,Option.bind,Pure.pure]
  have equal : some (SPromote.Static.Effects.mk [register.val] []) = some ⟨row.uses,row.definitions⟩ := by
    unfold Demand.effects at computed
    rw [raw] at computed
    dsimp only [Bind.bind,Option.bind,Pure.pure] at computed
    have filter : [register.val].filter (fun q => q != 30) = [register.val] := by
      simp only [List.filter_cons,List.filter_nil,bne_iff_ne.mpr ordinary,↓reduceIte]
    change some (SPromote.Static.Effects.mk ([register.val].filter (fun q => q != 30)) []) =
      some (SPromote.Static.Effects.mk row.uses row.definitions) at computed
    rw [filter] at computed
    exact computed
  have uses := congrArg SPromote.Static.Effects.uses (Option.some.inj equal)
  change [register.val] = row.uses at uses
  exact effects.uses register.val (uses ▸ List.mem_singleton_self register.val)

theorem flags_equal (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (next : List Nat)
    (values : Symbolic.Pair) (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (condition : BitVec 4) (sourceOffset targetOffset : Addr)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.branchCond condition sourceOffset))
    (targetDemand : TargetDemand.rowCheck sourceRow next targetRow (some (.branchCond condition targetOffset)) = true)
    (same : Symbolic.same (values.source 32) (values.target 32) = true) :
    ∀ placement, (sources placement).machine.flags = target.machine.flags := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow next targetRow _ targetDemand
  intro placement
  obtain ⟨environment,related,_bases⟩ := meaning placement
  exact ControlSelection.flags sourceRow.live targetRow.live values environment run.a.frames
    (sources placement).machine target.machine related (flags_needed sourceRow condition sourceOffset sourceEffects)
    (flags_needed (TargetEffects.row sourceRow targetRow effect) condition targetOffset targetEffects) same

theorem compare_equal (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (next : List Nat)
    (values : Symbolic.Pair) (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (width : Arm64.Width) (nonzero : Bool) (register : Fin 31) (sourceOffset targetOffset : Addr)
    (ordinary : register.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.compareBranch width nonzero (Recipe.reg register) sourceOffset))
    (targetDemand : TargetDemand.rowCheck sourceRow next targetRow (some (.compareBranch width nonzero (Recipe.reg register) targetOffset)) = true)
    (same : Symbolic.same (values.source register.val) (values.target register.val) = true) :
    ∀ placement, (sources placement).machine.x register = target.machine.x register := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow next targetRow _ targetDemand
  intro placement
  obtain ⟨environment,related,_bases⟩ := meaning placement
  exact JointValues.register sourceRow.live targetRow.live values environment run.a.frames
    (sources placement).machine target.machine related register
    (compare_needed sourceRow width nonzero register sourceOffset ordinary sourceEffects)
    (compare_needed (TargetEffects.row sourceRow targetRow effect) width nonzero register targetOffset ordinary targetEffects) same

theorem test_equal (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (next : List Nat)
    (values : Symbolic.Pair) (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (nonzero : Bool) (register : Fin 31) (bit : Nat) (sourceOffset targetOffset : Addr)
    (ordinary : register.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.testBranch nonzero (Recipe.reg register) bit sourceOffset))
    (targetDemand : TargetDemand.rowCheck sourceRow next targetRow (some (.testBranch nonzero (Recipe.reg register) bit targetOffset)) = true)
    (same : Symbolic.same (values.source register.val) (values.target register.val) = true) :
    ∀ placement, (sources placement).machine.x register = target.machine.x register := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow next targetRow _ targetDemand
  intro placement
  obtain ⟨environment,related,_bases⟩ := meaning placement
  exact JointValues.register sourceRow.live targetRow.live values environment run.a.frames
    (sources placement).machine target.machine related register
    (test_needed sourceRow nonzero register bit sourceOffset ordinary sourceEffects)
    (test_needed (TargetEffects.row sourceRow targetRow effect) nonzero register bit targetOffset ordinary targetEffects) same

theorem noncall_meaning (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (next : List Nat)
    (instruction : Arm64.Instr) (targetInstruction : Option Arm64.Instr) (values : Symbolic.Pair)
    (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (sourceEffects : DemandSound.CheckedEffects sourceRow instruction)
    (targetDemand : TargetDemand.rowCheck sourceRow next targetRow targetInstruction = true)
    (sourceControl : ControlRows.NonCall instruction)
    (targetControl : ∀ candidate ∈ targetInstruction.toList, ControlRows.NonCall candidate) :
    Meaning run sourceRow.out targetRow.out values
      (fun placement => Word.exec instruction (sources placement)) (optional targetInstruction target) := by
  intro placement
  obtain ⟨environment,related,bases⟩ := meaning placement
  refine ⟨environment,?_,bases⟩
  simpa only [Word.exec,optional_machine] using
    JointControl.carried sourceRow targetRow next instruction targetInstruction values environment run.a.frames
      (sources placement).machine target.machine related sourceEffects targetDemand sourceControl targetControl

#print axioms flags_equal
#print axioms compare_equal
#print axioms test_equal
end SClean.Split.Control
