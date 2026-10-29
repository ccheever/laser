import SClean.Split.Memory.Cleanup.MemoryFrames
import SClean.Split.Memory.Cleanup.Optional
import SClean.InstructionRows
import SClean.Split.Memory.Cleanup.PairFacts
import SClean.Split.Memory.Cleanup.LiveOperands

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Public bytes and relocated pool bytes remain available for the
next real load. Private dead stores frame public memory; indirect stores
require independently interpreted common address and payload registers.
-- @ref LLP 0002.003#34-producers — preserve local actual-read ingredients through source-selected writes.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.kept Position.point

def MemoryAfter (run : Run) (source target : FragmentV1Machine.State) : Prop :=
  MachineMemory.EqualOn (MachineMemory.Visible run.a) source target ∧
    ∀ i, i < 309 → source.machine.mem (sourcePool run.base+BitVec.ofNat 64 i) =
      target.machine.mem (targetPool run.a+BitVec.ofNat 64 i)

theorem store_retained (index : Nat) (bound : index < 8985) (instruction : Instr) (next : Option Instr)
    (source : Position.source index = instruction)
    (target : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (writes : SafetyShape.writes instruction = true) : next = some instruction := by
  have checked := InstructionRows.safety index bound
  unfold SafetyShape.rowCheck at checked
  rw [source,writes] at checked
  simp only [↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at checked
  rw [target,checked.1,checked.2]
  rfl

theorem no_store_target (index : Nat) (bound : index < 8985) (instruction candidate : Instr)
    (source : Position.source index = instruction) (retained : Position.kept index = true)
    (target : Position.target (Position.point index) = candidate)
    (writes : SafetyShape.writes instruction = false) : SafetyShape.writes candidate = false := by
  have checked := InstructionRows.safety index bound
  unfold SafetyShape.rowCheck at checked
  rw [source,writes] at checked
  simpa only [Bool.false_eq_true,↓reduceIte,retained,target,Bool.not_true,Bool.false_or,Bool.not_eq_true'] using checked

theorem memory_step (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (instruction : Instr) (next : Option Instr) (values result : Symbolic.Pair)
    (bound : index < 8985) (sourceShape : Position.source index = instruction)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (sourceDemand : Demand.rowCheck row instruction = true)
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (form : formCheck instruction next = true)
    (meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a) row.live targetRow.live values source.machine target.machine)
    (sourceSafe : ∀ event ∈ Lower.accesses instruction source.machine, FragmentV1Machine.AccessAllowed source event)
    (checked : Symbolic.step index row.out instruction next values = some result) :
    MemoryAfter run (Word.exec instruction source) (optionalState next target) := by
  by_cases writes : SafetyShape.writes instruction = true
  · have nextEq := store_retained index bound instruction next sourceShape targetShape writes
    rw [nextEq] at targetDemand form checked ⊢
    simp only [optionalState]
    cases instruction with
    | memory load size rt rn address =>
      cases load with
      | true => contradiction
      | false =>
        cases address with
        | offset offset =>
          by_cases direct : rn = 6
          · subst rn
            obtain ⟨left,right,leftRun,_rightRun⟩ := paired_runs _ _ values result checked
            obtain ⟨register,slot,rfl,rtEq,offsetEq⟩ := private_operation false size rt offset values.source left leftRun
            rw [rtEq,offsetEq] at sourceSafe ⊢
            let operation : SPromote.CopyMachine.Copy 3238 := .store register slot
            have equal := PrivateFrame.pair run.a run.memory run.contract source target operation operation pair.sourceBase pair.targetBase run.entry.frameNoWrap pair.memory
            have targetSafe := StoreSafety.scalar run.a run.base source target pair.sourceRegions pair.targetRegions .x register 6 (BitVec.ofNat 64 (8*slot.val))
              (pair.sourceBase.trans pair.targetBase.symm) sourceSafe
            exact ⟨equal,pools_framed run source target operation.instruction operation.instruction pair.sourceRegions pair.targetRegions sourceSafe targetSafe pair.pool⟩
          · have physical : rt.toNat < 31 ∧ rn.toNat < 31 ∧ rt.toNat ≠ 30 ∧ size ≠ .q := by
              simpa only [formCheck,if_neg direct,decide_eq_true_eq] using form
            obtain ⟨rtBound,rnBound,ordinary,scalar⟩ := physical
            let input : Fin 31 := ⟨rt.toNat,rtBound⟩
            let base : Fin 31 := ⟨rn.toNat,rnBound⟩
            have rtEq := SPromote.PrivateForm.register rt rtBound
            have rnEq := SPromote.PrivateForm.register rn rnBound
            have nonframe : base.val ≠ 6 := by intro same; exact direct (BitVec.eq_of_toNat_eq same)
            rw [rtEq,rnEq] at sourceDemand targetDemand checked sourceSafe ⊢
            have operands := store_operands row targetRow nextDemand values result index (sourcePool run.base) (targetPool run.a) run.a.frames source.machine target.machine size input base offset nonframe ordinary scalar meaning
              (DemandSound.valid row _ sourceDemand).checked _ targetDemand checked
            have equal := SPromote.MemoryFrame.common_store (MachineMemory.Visible run.a) source target size input base offset scalar operands.2.1 operands.2.2 pair.memory
            have targetSafe := StoreSafety.scalar run.a run.base source target pair.sourceRegions pair.targetRegions size input base offset operands.2.1 sourceSafe
            exact ⟨equal,pools_framed run source target _ _ pair.sourceRegions pair.targetRegions sourceSafe targetSafe pair.pool⟩
        | _ =>
          simp only [Symbolic.step,Symbolic.pairedOrdinary,Symbolic.ordinary,Symbolic.executeScalar,Scalar.compile,
            Bind.bind,Option.bind] at checked
          contradiction
    | pair load width rt rt2 rn address =>
      simp only [Symbolic.step,Symbolic.pairedOrdinary,Symbolic.ordinary,Symbolic.executeScalar,Scalar.compile,
        Bind.bind,Option.bind] at checked
      contradiction
    | _ => contradiction
  · have noWrites : SafetyShape.writes instruction = false := Bool.eq_false_iff.mpr writes
    have leftFrame := no_store_frame instruction source noWrites
    have rightFrame : ∀ address, (optionalState next target).machine.mem address = target.machine.mem address ∧
        (optionalState next target).initialized address = target.initialized address := by
      cases next with
      | none => exact fun _ => ⟨rfl,rfl⟩
      | some candidate =>
        have retained : Position.kept index = true := by
          cases kept : Position.kept index with
          | false => simp only [kept,Bool.false_eq_true,↓reduceIte] at targetShape; cases targetShape
          | true => rfl
        have targetEq : Position.target (Position.point index) = candidate := by
          simpa only [retained,↓reduceIte,Option.some.injEq] using targetShape.symm
        exact no_store_frame candidate target (no_store_target index bound instruction candidate sourceShape retained targetEq noWrites)
    refine ⟨SPromote.MemoryFrame.pair_frame _ source target _ _ pair.memory (fun address _ => leftFrame address) (fun address _ => rightFrame address),?_⟩
    intro i within
    exact (leftFrame _).1.trans ((pair.pool i within).trans (rightFrame _).1.symm)

#print axioms memory_step
end SClean.Split.Memory.Cleanup
