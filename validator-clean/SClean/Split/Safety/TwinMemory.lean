import SClean.Split.Safety.TwinRelation

/-!
[inferred] Common-source reads consume the disjoint-reference permission
intersection and the real protected-byte footprint. Saved-link payloads are
excluded from ordinary byte equality.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret common reads using actual caller-region and byte witnesses.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem twin_source_regions (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) :
    source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base) ∧
      other.entry.regions = entryRegions lexerS3 (shadowInput run) := by
  constructor
  · rw [related.sourceEntry]
    rfl
  · rw [related.otherEntry]
    rfl

theorem twin_common_range (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (event : Lower.Access) (positive : 0 < event.bytes)
    (sourceAllowed : FragmentV1Machine.AccessAllowed source event)
    (otherAllowed : FragmentV1Machine.AccessAllowed other event) : FixedRange run.a event := by
  have regions := twin_source_regions run index source other related
  exact common_range_of_shadow run source other event positive regions.1 regions.2 sourceAllowed otherAllowed

theorem twin_read_bytes (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (event : Lower.Access)
    (range : FixedRange run.a event)
    (outside : SPromote.Scope.Outside run.a.frames SPromote.Context.links event.addr event.bytes) :
    source.machine.mem.readLE event.addr event.bytes = other.machine.mem.readLE event.addr event.bytes := by
  apply Lower.readLE_congr
  intro byte bound
  exact (related.memory _ ⟨fixed_bytes run.a event range byte bound,outside byte bound⟩).1

theorem twin_read_value (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (size : Arm64.Size) (base : Fin 31) (offset : Addr)
    (address : source.machine.x base = other.machine.x base)
    (sourceAllowed : FragmentV1Machine.AccessAllowed source ⟨true,source.machine.x base+offset,size.bytes⟩)
    (otherAllowed : FragmentV1Machine.AccessAllowed other ⟨true,other.machine.x base+offset,size.bytes⟩)
    (outside : SPromote.Scope.Outside run.a.frames SPromote.Context.links (source.machine.x base+offset) size.bytes) :
    LoadInterpretation.value source.machine size base offset = LoadInterpretation.value other.machine size base offset := by
  have positive : 0 < size.bytes := by cases size <;> decide
  rw [←address] at otherAllowed
  have range := twin_common_range run index source other related _ positive sourceAllowed otherAllowed
  have bytes := twin_read_bytes run index source other related _ range outside
  unfold LoadInterpretation.value
  rw [←address]
  exact congrArg (BitVec.setWidth 64) bytes

theorem twin_memory_no_stores (run : Run) (source other : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (memory : MachineMemory.EqualOn (twinDomain run) source other)
    (left : Arm64.Conformance.stores instruction source.machine = [])
    (right : Arm64.Conformance.stores instruction other.machine = []) :
    MachineMemory.EqualOn (twinDomain run) (Word.exec instruction source) (Word.exec instruction other) :=
  SPromote.MemoryFrame.pair_frame _ source other _ _ memory
    (SPromote.MemoryFrame.no_stores _ instruction source left)
    (SPromote.MemoryFrame.no_stores _ instruction other right)

theorem twin_memory_store (run : Run) (source other : FragmentV1Machine.State)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (address : source.machine.x base = other.machine.x base)
    (value : source.machine.x input = other.machine.x input)
    (memory : MachineMemory.EqualOn (twinDomain run) source other) :
    MachineMemory.EqualOn (twinDomain run)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) other) :=
  SPromote.MemoryFrame.common_store _ source other size input base offset scalar address value memory

theorem twin_link_store_frame (run : Run) (source : FragmentV1Machine.State)
    (slot : Fin 3238) (member : 8*slot.val ∈ SPromote.Context.links)
    (base : source.machine.x 6 = run.a.frames) :
    ∀ address, twinDomain run address →
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem address = source.machine.mem address ∧
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized address = source.initialized address := by
  apply SPromote.MemoryFrame.exec_frame
  intro address visible storeAddress bytes stored byte bound
  simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,Prod.mk.injEq,
    show source.machine.readX 6 true = source.machine.x 6 from rfl,base] at stored
  rcases stored with ⟨rfl,rfl⟩
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using visible.2 (8*slot.val) member byte bound

end SClean.Split.Safety
