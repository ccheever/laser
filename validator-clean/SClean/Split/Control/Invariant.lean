import SClean.Split.Control.ReadProvenance
import SClean.Split.Control.PoolProvenance
import SClean.Split.Control.PoolTail
import SClean.ExecutablePath
import SClean.ReservedRows
import SClean.JointRows
import SClean.InitialValues
import SClean.PoolValues
import SClean.TableInterpretation
import SClean.TableDomain

/-!
[inferred] Control uses a family of actual, safely completing promoted
references. The cleaned state is common to that family. Live data is related
through a separate environment for each placement; link origins remain
separate from scalar values. No other split row is assumed.
-- @ref LLP 0002.003#34-producers — carry the semantic meanings needed to interpret the checked control predicates.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] SPromote.Target.bundle SPromote.Context.proposal bundle

def optional (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  match instruction with
  | none => target
  | some instruction => Word.exec instruction target

def selected (index : Nat) : Option Arm64.Instr :=
  if Position.kept index then some (Position.target (Position.point index)) else none

theorem optional_machine (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) :
    (optional instruction target).machine = JointInterpretation.optional instruction target.machine := by
  cases instruction <;> rfl

theorem optional_entry (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) :
    (optional instruction target).entry = target.entry := by
  cases instruction <;> rfl

theorem target_bound (index : Nat) (bound : index < 8985) (kept : Position.kept index = true) :
    Position.point index < 6027 := by
  have checked := PositionSound.row_checked index bound
  simp only [Position.rowCheck,Bool.and_eq_true] at checked
  simpa only [kept,Bool.not_true,Bool.false_or,decide_eq_true_eq] using checked.1.2

theorem target_lookup (index : Nat) (bound : index < 8985) (kept : Position.kept index = true) :
    cleanImage.intentions[Position.point index]? = some (Position.target (Position.point index)) := by
  have inside : Position.point index < cleanImage.intentions.length := by
    rw [DecodeFacts.instruction_count]
    exact target_bound index bound kept
  have lookup := TargetLookup.instruction (Position.point index) (target_bound index bound kept)
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at lookup
  rw [List.getElem?_eq_getElem inside,lookup]

structure Heap (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) : Prop where
  certified : ∀ placement, Certified run placement (sources placement)
  targetEntry : target.entry = run.target.entry
  sourceBase : ∀ placement, (sources placement).machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : ∀ placement, (sources placement).machine.sp = target.machine.sp
  sourceRuntime : ∀ placement, ExecutablePath.Runtime lexerS3 SPromote.promotedImage (sources placement)
  targetRuntime : ExecutablePath.Runtime lexerS3 cleanImage target
  memory : ∀ placement, MachineMemory.EqualOn (MachineMemory.Visible run.a) (sources placement) target

theorem Heap.sourceRegions {run sources target} (heap : Heap run sources target) :
    ∀ placement, (sources placement).entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a placement.val) := by
  intro placement
  rw [(heap.certified placement).1]
  rfl

theorem Heap.targetRegions {run sources target} (heap : Heap run sources target) :
    target.entry.regions = entryRegions lexerS3 run.a := by
  rw [heap.targetEntry,run.entry.canonical]
  rfl

theorem initial_heap (run : Run) : Heap run (reference run) run.target := by
  have frameBase : run.target.machine.x 6 = run.a.frames := run.machine.2.2.2.2.2.2.2.2
  refine ⟨reference_certified run,rfl,fun _ => frameBase,frameBase,fun _ => rfl,?_,?_,?_⟩
  · intro placement
    exact ExecutablePath.Runtime.entry lexerS3 SPromote.promotedImage _ _
      (ReferenceContract.admitted run.a run.memory run.target run.contract run.machine run.entry placement.property)
      (ReferenceEntry.artifact run.a placement.val run.target placement.property run.entry)
  · exact ExecutablePath.Runtime.entry lexerS3 cleanImage _ _
      (SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine) run.entry
  · intro placement
    exact MachineMemory.visible_entry run.a placement.val run.memory run.target
      run.contract run.machine run.entry placement.property

def Meaning (run : Run) (sourceLive targetLive : List Nat) (values : Symbolic.Pair)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State) : Prop :=
  ∀ placement, ∃ environment,
    JointRows.Related sourceLive targetLive values environment run.a.frames (sources placement).machine target.machine ∧
    PoolValues.Bases environment (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940)
      (run.a.imageBase+BitVec.ofNat 64 24108)

def Live (run : Run) (live : List Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) : Prop :=
  ∀ placement, ∀ q ∈ live, Interpretation.valid q = true →
    Interpretation.view run.a.frames (sources placement).machine q = Interpretation.view run.a.frames target.machine q

theorem initial_live (run : Run) (live : List Nat) : Live run live (reference run) run.target := by
  intro placement q _member _valid
  exact InitialValues.view run.a placement.val run.memory run.target run.contract placement.property q

theorem meaning_initial (run : Run) (block : BlockData.Block) (sourceLive targetLive : List Nat)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (live : Live run block.live sources target) (stack : ∀ placement, (sources placement).machine.sp = target.machine.sp) :
    Meaning run sourceLive targetLive (Symbolic.initial block.live) sources target := by
  intro placement
  let environment := ValueInterpretation.initialEnvironment run.a.frames
    (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108)
    (sources placement).machine target.machine
  have initial := ValueInterpretation.initial run.a.frames
    (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108)
    (sources placement).machine target.machine
    block.live (live placement) (stack placement)
  exact ⟨environment,⟨fun q _ allowed => initial.1 q trivial allowed,
    fun q _ allowed => initial.2 q trivial allowed⟩,PoolValues.initial _ _ _ _ _⟩

theorem meaning_reify (run : Run) (sourceLive targetLive : List Nat) (values : Symbolic.Pair)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State) (keys : List Nat)
    (sourceKeys : ∀ q ∈ sourceLive, q ∈ keys) (targetKeys : ∀ q ∈ targetLive, q ∈ keys) (stackKey : 33 ∈ keys)
    (meaning : Meaning run sourceLive targetLive values sources target) :
    Meaning run sourceLive targetLive (Tables.interpret (Tables.reify keys values)) sources target := by
  intro placement
  obtain ⟨environment,related,bases⟩ := meaning placement
  exact ⟨environment,⟨TableInterpretation.represents keys _ _ environment run.a.frames _ related.1
    (fun q member => member.elim (sourceKeys q) (fun same => same ▸ stackKey)),
    TableInterpretation.represents keys _ _ environment run.a.frames _ related.2
    (fun q member => member.elim (targetKeys q) (fun same => same ▸ stackKey))⟩,bases⟩

theorem runtime_stores (p : Program) (image : Image) (state : FragmentV1Machine.State)
    (runtime : ExecutablePath.Runtime p image state) (instruction : Arm64.Instr)
    (safe : ∀ base bytes, (base,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      AccessAllowed state ⟨false,base,bytes⟩) :
    ExecutablePath.Runtime p image (Word.exec instruction state) := by
  refine ⟨?_,runtime.compatible,runtime.regions,runtime.aligned,runtime.nowrap,runtime.extent⟩
  apply Word.placed_of_memory_frame _ _ _ _ runtime.placed
  intro j within k bound
  apply Arm64.Conformance.exec_frame
  intro base bytes stored byte byteBound
  apply Word.write_outside_immutable state runtime.compatible base bytes (safe base bytes stored)
    ⟨"$image",.constant,state.entry.input.imageBase,state.entry.input.imageBytes,4,false⟩
  · rw [runtime.regions]
    simp [entryRegions]
  · rfl
  · change state.entry.input.imageBase.toNat ≤
        (state.entry.input.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k).toNat ∧
      (state.entry.input.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k).toNat <
        state.entry.input.imageBase.toNat+state.entry.input.imageBytes
    rw [BitVec.add_assoc,←BitVec.ofNat_add,Lower.add_toNat _ (4*j+k) (by have := runtime.nowrap; omega),runtime.extent]
    omega
  · exact byteBound

theorem heap_advance (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target) (index : Nat) (bound : index < 8985)
    (sourcePC : ∀ placement, (sources placement).machine.pc =
      BitVec.ofNat 64 placement.val+BitVec.ofNat 64 (4*index))
    (memory : ∀ placement, MachineMemory.EqualOn (MachineMemory.Visible run.a)
      (Word.exec (Position.source index) (sources placement)) (optional (selected index) target))
    (stores : ∀ instruction, selected index = some instruction →
      ∀ base bytes, (base,bytes) ∈ Arm64.Conformance.stores instruction target.machine →
        AccessAllowed target ⟨false,base,bytes⟩) :
    Heap run (fun placement => Word.exec (Position.source index) (sources placement))
      (optional (selected index) target) := by
  have nextSource := fun placement => certified_next run placement (sources placement) index bound
    (heap.certified placement) (sourcePC placement)
  have sourceReserved := ReservedRows.source index bound
  have targetReserved : ∀ instruction, selected index = some instruction → ReservedInstruction instruction := by
    intro instruction same
    unfold selected at same
    split at same
    · rename_i kept
      cases same
      exact ReservedRows.target _ (target_bound index bound kept)
    · contradiction
  refine ⟨fun placement => (nextSource placement).2.2,?_,?_,?_,?_,?_,?_,memory⟩
  · rw [optional_entry]
    exact heap.targetEntry
  · intro placement
    exact ((sourceReserved (sources placement).machine).2.1).trans (heap.sourceBase placement)
  · cases next : selected index with
    | none => exact heap.targetBase
    | some instruction => exact ((targetReserved instruction next target.machine).2.1).trans heap.targetBase
  · intro placement
    have sourceSP := (sourceReserved (sources placement).machine).1
    cases next : selected index with
    | none => exact sourceSP.trans (heap.stack placement)
    | some instruction =>
      exact sourceSP.trans ((heap.stack placement).trans ((targetReserved instruction next target.machine).1).symm)
  · intro placement
    exact (heap.sourceRuntime placement).after _ (nextSource placement).1
  · cases next : selected index with
    | none => exact heap.targetRuntime
    | some instruction => exact runtime_stores _ _ _ heap.targetRuntime instruction (stores instruction next)

#print axioms initial_heap
#print axioms heap_advance
end SClean.Split.Control
