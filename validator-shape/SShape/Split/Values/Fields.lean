import SShape.Split.Values.Machine

/-!
[inferred] Data fields advance independently of the choice of the next PC.
Nonstores frame all bytes; equal stores and link stores use separate rules.
-- @ref LLP 0002.003#34-producers — compose memory and code-origin fields for one actual instruction.
-/
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev loadValue := STune.Split.Values.loadValue

structure DataAfter (run : SShape.Run) (source target : FragmentV1Machine.State) : Prop where
  memory : SPromote.MemoryFrame.EqualOn (Monitor.Domain run.a) source target
  link : Links.Tagged run.a.imageBase (run.target.machine.x 30) (source.machine.x 30) (target.machine.x 30)
  words : Links.LinkPairs run.a.frames (Links.Tagged run.a.imageBase (run.target.machine.x 30)) source target

theorem frame_fields (run : SShape.Run) (index : Nat) (source target nextSource nextTarget : FragmentV1Machine.State)
    (pair : MachinePair run index source target)
    (left : ∀ address, nextSource.machine.mem address = source.machine.mem address ∧ nextSource.initialized address = source.initialized address)
    (right : ∀ address, nextTarget.machine.mem address = target.machine.mem address ∧ nextTarget.initialized address = target.initialized address)
    (link : Links.Tagged run.a.imageBase (run.target.machine.x 30) (nextSource.machine.x 30) (nextTarget.machine.x 30)) :
    DataAfter run nextSource nextTarget := by
  refine ⟨SPromote.MemoryFrame.pair_frame _ source target nextSource nextTarget pair.memory
    (fun address _ => left address) (fun address _ => right address),link,?_⟩
  intro offset member initialized
  have sourceMemory : nextSource.machine.mem = source.machine.mem := funext (fun address => (left address).1)
  have targetMemory : nextTarget.machine.mem = target.machine.mem := funext (fun address => (right address).1)
  rw [sourceMemory,targetMemory]
  exact pair.words offset member ((left _).2.symm.trans initialized)

theorem no_store_frame (instruction : Instr) (state : FragmentV1Machine.State)
    (empty : Arm64.Conformance.stores instruction state.machine = []) :
    ∀ address, (Word.exec instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec instruction state).initialized address = state.initialized address := by
  intro address
  exact SPromote.MemoryFrame.no_stores (fun _ => True) instruction state empty address trivial

theorem link_store_frame (a : EntryInput) (state : FragmentV1Machine.State) (offset : Nat)
    (member : offset ∈ SPromote.Context.links) (base : state.machine.x 6 = a.frames) :
    ∀ address, Monitor.Domain a address →
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 offset))) state).machine.mem address = state.machine.mem address ∧
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 offset))) state).initialized address = state.initialized address := by
  apply SPromote.MemoryFrame.exec_frame
  intro location domain store bytes stored byte bound
  simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,Prod.mk.injEq,
    show state.machine.readX 6 true = state.machine.x 6 from rfl,base] at stored
  rcases stored with ⟨rfl,rfl⟩
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using domain.2 offset member byte bound

theorem ordinary_read (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (size : Arm64.Size) (rt rn dst base : Reg) (mode addr : Address)
    (ordinary : rt ≠ 30) (primitive : Monitor.Footprint run.a (.memory true size rt rn mode) source)
    (address : (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine base addr).1) :
    loadValue source.machine size rn mode = loadValue target.machine size base addr := by
  have primitive : SPromote.Scope.Outside run.a.frames SPromote.Context.links (Arm64.address source.machine rn mode).1 size.bytes ∧
      (true = true → ∀ byte, byte < size.bytes →
        SClean.MachineMemory.Ordinary run.a ((Arm64.address source.machine rn mode).1+BitVec.ofNat 64 byte) ∨
        STune.Split.Values.SourceReads.PoolContains run.a ((Arm64.address source.machine rn mode).1+BitVec.ofNat 64 byte)) := by
    simpa only [Monitor.Footprint,STune.Split.Values.SourceReads.Primitive,ordinary,↓reduceIte] using primitive
  unfold loadValue STune.Split.Values.loadValue
  rw [←address]
  congr 1
  apply Lower.readLE_congr
  intro byte bound
  exact (pair.memory _ ⟨primitive.2 rfl byte bound,primitive.1 byte bound⟩).1

#print axioms frame_fields
#print axioms ordinary_read
end SShape.Split.Values
