import SClean.Split.Control.Invariant
import SClean.JointRows
import SClean.StoreSafety
import SClean.SafetyShape
import SClean.InstructionRows

/-!
[inferred] Ordinary rows preserve visible memory because their only stores
are bounded private copies. Store permission is transferred independently of
payload equality; dead private payloads are allowed to differ.
-- @ref LLP 0002.003#34-producers — compose actual ordinary execution with the control lane's reference family.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] SPromote.Target.bundle SPromote.Context.proposal bundle

theorem scalar_no_stores (instruction : Arm64.Instr) (values : Nat → Term)
    (next : Nat → Term) (checked : Symbolic.executeScalar instruction values = some next)
    (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  unfold Symbolic.executeScalar at checked
  cases instruction <;> simp only [Scalar.compile] at checked <;> first | contradiction | rfl

theorem ordinary_store_addresses (instruction : Arm64.Instr) (values next : Nat → Term)
    (source target : Arm64.State) (base : source.x 6 = target.x 6)
    (checked : Symbolic.ordinary instruction values = some next) :
    Arm64.Conformance.stores instruction source = Arm64.Conformance.stores instruction target := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    cases load with
    | true => rfl
    | false =>
      change [(source.x 6+offset,8)] = [(target.x 6+offset,8)]
      rw [base]
  · rw [scalar_no_stores instruction values next checked source,
      scalar_no_stores instruction values next checked target]

theorem ordinary_frame (run : Run) (instruction : Arm64.Instr) (values next : Nat → Term)
    (state : FragmentV1Machine.State) (base : state.machine.x 6 = run.a.frames)
    (checked : Symbolic.ordinary instruction values = some next) :
    ∀ address, MachineMemory.Visible run.a address →
      (Word.exec instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec instruction state).initialized address = state.initialized address := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rename_i load rt offset
    split at checked
    · rename_i eligible
      let register : Fin 31 := ⟨rt.toNat,eligible.2.2⟩
      let slot : Fin 3238 := ⟨offset.toNat/8,by have := eligible.2.1; omega⟩
      have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; have := eligible.1; omega
      have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      have registerEq : Recipe.reg register = rt := by apply BitVec.eq_of_toNat_eq; rw [Recipe.reg_toNat]
      have nowrap := run.entry.frameNoWrap
      change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
      cases load with
      | false =>
        have result := PrivateFrame.copy (MachineMemory.Visible run.a) run.a.frames state
          (.store register slot) base nowrap (PrivateFrame.outside run.a run.memory run.contract)
        change ∀ address, MachineMemory.Visible run.a address →
          (Word.exec (.memory false .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).machine.mem address = state.machine.mem address ∧
          (Word.exec (.memory false .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).initialized address = state.initialized address at result
        rw [registerEq,offsetEq] at result
        exact result
      | true =>
        have result := PrivateFrame.copy (MachineMemory.Visible run.a) run.a.frames state
          (.load register slot) base nowrap (PrivateFrame.outside run.a run.memory run.contract)
        change ∀ address, MachineMemory.Visible run.a address →
          (Word.exec (.memory true .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).machine.mem address = state.machine.mem address ∧
          (Word.exec (.memory true .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).initialized address = state.initialized address at result
        rw [registerEq,offsetEq] at result
        exact result
    · contradiction
  · exact SPromote.MemoryFrame.no_stores _ instruction state (scalar_no_stores instruction values next checked state.machine)

theorem ordinary_pair_memory (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (instruction : Arm64.Instr) (targetInstruction : Option Arm64.Instr) (values next : Symbolic.Pair)
    (checked : Symbolic.pairedOrdinary instruction targetInstruction values = some next) :
    ∀ placement, MachineMemory.EqualOn (MachineMemory.Visible run.a)
      (Word.exec instruction (sources placement)) (optional targetInstruction target) := by
  unfold Symbolic.pairedOrdinary at checked
  cases left : Symbolic.ordinary instruction values.source with
  | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
  | some leftValues =>
    cases right : Symbolic.optional targetInstruction values.target with
    | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
    | some rightValues =>
      intro placement
      apply SPromote.MemoryFrame.pair_frame _ _ _ _ _ (heap.memory placement)
        (ordinary_frame run instruction values.source leftValues (sources placement) (heap.sourceBase placement) left)
      cases targetInstruction with
      | none => intro address _; exact ⟨rfl,rfl⟩
      | some targetInstruction => exact ordinary_frame run targetInstruction values.target rightValues target heap.targetBase right

theorem selected_store_safe (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target) (index : Nat) (bound : index < 8985)
    (sourcePC : ∀ placement, (sources placement).machine.pc =
      BitVec.ofNat 64 placement.val+BitVec.ofNat 64 (4*index))
    (same : ∀ placement, Arm64.Conformance.stores (Position.source index) (sources placement).machine =
      Arm64.Conformance.stores (Position.source index) target.machine) :
    ∀ instruction, selected index = some instruction →
      ∀ base bytes, (base,bytes) ∈ Arm64.Conformance.stores instruction target.machine →
        AccessAllowed target ⟨false,base,bytes⟩ := by
  intro instruction selectedEq base bytes stored
  have shape := InstructionRows.safety index bound
  by_cases writes : SafetyShape.writes (Position.source index) = true
  · simp only [SafetyShape.rowCheck,writes,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at shape
    have actual : instruction = Position.source index := by
      have found : Position.target (Position.point index) = instruction := by
        simpa only [selected,shape.1,↓reduceIte,Option.some.injEq] using selectedEq
      exact found.symm.trans shape.2
    subst instruction
    let placement : Placement run := ⟨run.base,run.space⟩
    have before := (certified_next run placement (sources placement) index bound
      (heap.certified placement) (sourcePC placement)).1
    have access := Word.store_access (Position.source index) (sources placement).machine base bytes (same placement ▸ stored)
    exact StoreSafety.allowed run.a placement.val (sources placement) target _ (heap.sourceRegions placement)
      heap.targetRegions rfl (before _ access)
  · have noWrite : SafetyShape.writes (Position.source index) = false := Bool.eq_false_iff.mpr writes
    have kept : Position.kept index = true := by
      unfold selected at selectedEq
      split at selectedEq
      · assumption
      · contradiction
    have actual : instruction = Position.target (Position.point index) := by
      simpa only [selected,kept,↓reduceIte,Option.some.injEq] using selectedEq.symm
    subst instruction
    simp only [SafetyShape.rowCheck,noWrite,Bool.false_eq_true,↓reduceIte,kept,Bool.not_true,Bool.false_or,Bool.not_eq_true'] at shape
    have none := SafetyShape.no_stores _ shape target.machine
    rw [none] at stored
    contradiction

theorem ordinary_meaning (run : Run) (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (instruction : Arm64.Instr) (targetInstruction : Option Arm64.Instr) (values next : Symbolic.Pair)
    (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (sourceDemand : Demand.rowCheck sourceRow instruction = true)
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow targetInstruction = true)
    (sourceData : sourceRow.out.all DataDemand.data = true) (targetData : targetRow.out.all DataDemand.data = true)
    (sourceLinks : ∀ load offset, instruction = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (targetLinks : ∀ candidate ∈ targetInstruction.toList, ∀ load offset,
      candidate = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (sourceForm : PureForms.check instruction = true)
    (targetForm : ∀ candidate ∈ targetInstruction.toList, PureForms.check candidate = true)
    (checked : Symbolic.pairedOrdinary instruction targetInstruction values = some next) :
    Meaning run sourceRow.out targetRow.out next
      (fun placement => Word.exec instruction (sources placement)) (optional targetInstruction target) := by
  intro placement
  obtain ⟨environment,related,bases⟩ := meaning placement
  have nowrap := run.entry.frameNoWrap
  change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
  have result := JointRows.ordinary sourceRow targetRow nextDemand instruction targetInstruction values next
    environment run.a.frames (sources placement).machine target.machine (heap.sourceBase placement) heap.targetBase nowrap
    related sourceDemand targetDemand sourceData targetData sourceLinks targetLinks sourceForm targetForm checked
  refine ⟨environment,?_,bases⟩
  simpa only [Word.exec,optional_machine] using result

#print axioms ordinary_pair_memory
#print axioms ordinary_meaning
end SClean.Split.Control
