/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataFieldStore.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicData
import S4Homes.Recipe.Data.FieldStore

/-!
[inferred] Strengthen the actual field recipe with public byte scope. Value,
safety and complete home-relation arguments are reused from existing lowering.
-- @ref LLP 0002.003#34-producers — retain public access provenance through scalar field execution.
-/
namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.Data
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem field_store (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : DataRel p image a ir s) (ty : Ty) (scalar : ty ≠ .lane128) (addr : Addr)
    (region : Name) (role : BufferRole) (site : Site) (value : Value)
    (typed : ty.accepts value = true)
    (allowed : Showcase.FragmentV1.AccessAllowed p a ir.state ⟨region, role, true, addr, ty.bytes, site⟩)
    (nonprivate : role ≠ .frames) (address : s.machine.x 1 = addr) (valueAt : s.machine.x 0 = valueBits value)
    (start : Nat) (slice : S4Homes.Recipe.Data.CodeSlice image (S4Homes.Recipe.Data.fieldStore ty) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (publicBytes : ∀ byte, byte < ty.bytes → SClean.Split.Values.Source.Byte scopeFrame codeBase (addr+BitVec.ofNat 64 byte)) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧
      DataRel p image a {ir with state := ({ir.state with mem := value.write ir.state.mem addr}).markInitialized addr ty.bytes} t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (start+4*(S4Homes.Recipe.Data.fieldStore ty).length) := by
  obtain ⟨oldPC, related⟩ := data
  have data : DataRel p image a ir s := ⟨oldPC, related⟩
  have bytes := (scalar_size_bytes ty scalar).1
  have linear : Validator.Lower.FragmentV1.Recipe.linear (S4Homes.Recipe.Data.fieldStore ty) = true := compactMemoryAt_linear _ _ _ _ _
  have located := S4Homes.Recipe.Data.CodeSlice.located (s := s) slice linear related.snapshot.1 pc
  have access := source_access_machine data allowed nonprivate
  have code : S4Homes.Recipe.Data.fieldStore ty = [.memory false (scalarSize ty) (reg 0) (reg 1) (.offset 0)] := by
    simp only [S4Homes.Recipe.Data.fieldStore, compactMemoryAt, directOffset_zero, ite_true]
    rfl
  have safe : Word.Safe (S4Homes.Recipe.Data.fieldStore ty) s := by
    rw [code]
    refine ⟨?_, trivial⟩
    intro event hm
    have same : event = ⟨false, addr, ty.bytes⟩ := by
      have zero (x : Addr) : x+(0 : Addr) = x := BitVec.add_zero x
      simpa only [Lower.accesses, Arm64.address, read_reg, address, zero, bytes, List.mem_singleton] using hm
    exact same ▸ access
  let t := Word.execute (S4Homes.Recipe.Data.fieldStore ty) s
  have memory : t.machine.mem = value.write s.machine.mem addr := by
    rw [Word.execute_machine, S4Homes.Recipe.Data.fieldStore, compactMemoryAt_store _ _ _ _ _ (scalarSize_ne_q _ scalar) (by decide) (by decide)]
    have zero (x : Addr) : x+BitVec.ofNat 64 0 = x := BitVec.add_zero x
    rw [address, zero, valueAt]
    exact S4Homes.Recipe.Data.scalar_store_value ty value s.machine.mem addr scalar typed
  have privateSlot (offset : Nat) (bound : offset+8 ≤ p.entry.frameBytes) :
      SlotSame s t (a.frames+BitVec.ofNat 64 offset) := by
    have sameByte (i : Nat) (hi : i < 8) := Simulation.Statements.Data.compactStore_outside_scalar s (scalarSize ty) 0 1 0
      (scalarSize_ne_q ty scalar) (by decide) (by decide) (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i)
      (fun j hj => by
        have separate := S4Homes.Recipe.Data.source_store_private_ne s.entry.machine.mem related.entryContract related.artifactEntry.frameNoWrap
          allowed nonprivate offset bound i hi j (bytes ▸ hj)
        have zero (x : Addr) : x+BitVec.ofNat 64 0 = x := BitVec.add_zero x
        simpa only [address, zero] using separate)
    exact ⟨Lower.readLE_congr _ _ _ _ (fun i hi => (sameByte i hi).1), fun i hi => (sameByte i hi).2⟩
  have same : LiveSlotsSame image a ir s t := by
    intro frame active layout hl function offset hm
    exact privateSlot (layout.offset+offset) (allocation_slot_bound p image.allocation static.allocation layout hl offset (live_is_slot _ _ hm))
  have header : 80 ≤ p.entry.frameBytes := by
    obtain ⟨layout, hl, _⟩ := related.current
    have lower := (static.allocation.2.2.1 layout hl).1
    have upper := allocation_slot_bound p image.allocation static.allocation layout hl layout.savedLink (by simp [FunctionFrame.slots])
    omega
  have preserved := Word.reserved_execute (S4Homes.Recipe.Data.fieldStore ty) s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  refine ⟨t, ⟨_,rfl,located,safe,PublicData.store scopeFrame codeBase s ty addr address (fun byte bound => Or.inl (publicBytes byte bound))⟩, ?_, ?_⟩
  · apply S4Homes.Recipe.Data.dataRel_public_effect static (s := withPC s oldPC) (t := t) related
      (value.write ir.state.mem addr) ((ir.state.markInitialized addr ty.bytes).initialized) same
      (Word.execute_entry _ _) (S4Homes.Recipe.Data.placed_safe_code data _ safe)
    · intro r hr role address inside
      rw [memory]
      exact value_write_congr_at value s.machine.mem ir.state.mem addr address (related.publicMemory r hr role address inside)
    · intro r hr role publicAddr inside
      exact S4Homes.Recipe.Data.store_initialized_at s ir.state ty addr publicAddr address access.1 scalar (related.publicInitialized r hr role publicAddr inside)
    · intro j hj
      exact privateSlot (8*j) (by omega)
    · intro layout hl home hm r hr
      have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r hr).1
      rw [Word.execute_machine]
      exact compactMemoryAt_store_other _ _ _ _ _ _ (scalarSize_ne_q _ scalar) (by intro same; have := congrArg Fin.val same; omega)
    · exact preserved.2.1
    · exact preserved.1
    · exact preserved.2.2
  · rw [Word.execute_machine, linear_pc _ _ linear, pc, BitVec.ofNat_add, BitVec.add_assoc]

#print axioms field_store
end SClean.Split.Values.Source.ScopedData
