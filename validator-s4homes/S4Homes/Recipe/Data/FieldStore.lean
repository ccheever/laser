import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Memory
import S4Homes.Recipe.Data.PublicRelation

/-!
[observed] Syntax port of `S4Homes/R3/Data/FieldStore.lean` to the atomic recipe builder.

[inferred] A public scalar store has the same byte and initialization
effects as the source store, and cannot touch private live storage.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the store relation from the actual checked access.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def fieldStore (ty : Ty) : List Arm64.Instr := compactMemoryAt false (scalarSize ty) 0 1 0

theorem scalar_store_value (ty : Ty) (value : Value) (mem : Mem) (addr : Addr)
    (scalar : ty ≠ .lane128) (typed : ty.accepts value = true) :
    mem.writeLE addr (scalarSize ty).bytes ((valueBits value).setWidth (8*(scalarSize ty).bytes)) = value.write mem addr := by
  cases ty with
  | lane128 => exact False.elim (scalar rfl)
  | bool => cases value with
    | bool b => cases b <;> rfl
    | bits | lane128 => cases typed
  | int width sign kind =>
    cases value with
    | bool | lane128 => cases typed
    | bits other bits =>
      have widthEq : width = other := by cases width <;> cases other <;> first | rfl | cases typed
      subst other
      cases width <;> simp [scalarSize, valueBits, Value.write, Arm64.Size.bytes, Width.bits, BitVec.setWidth_setWidth_of_le]

theorem store_initialized_at (s : FragmentV1Machine.State) (state : State) (ty : Ty) (addr address : Addr)
    (register : s.machine.x 1 = addr) (nowrap : addr.toNat+ty.bytes ≤ 2^64)
    (scalar : ty ≠ .lane128) (old : s.initialized address = state.initialized address) :
    (Word.execute (fieldStore ty) s).initialized address = (state.markInitialized addr ty.bytes).initialized address := by
  have bytes := (scalar_size_bytes ty scalar).1
  have code : fieldStore ty = [.memory false (scalarSize ty) (reg 0) (reg 1) (.offset 0)] := by
    simp only [fieldStore, compactMemoryAt, directOffset_zero, ite_true]
    rfl
  rw [code]
  apply Bool.eq_iff_iff.mpr
  have written : FragmentV1Machine.written (.memory false (scalarSize ty) (reg 0) (reg 1) (.offset 0)) s.machine address = true ↔
      ∃ j, j < ty.bytes ∧ address = addr+BitVec.ofNat 64 j := by
    simp [FragmentV1Machine.written, Arm64.Conformance.stores, Arm64.address, read_reg,
      register, bytes, List.any_eq_true, List.mem_range, beq_iff_eq]
  simp only [Word.execute, Word.exec, Bool.or_eq_true, written, State.markInitialized,
    Bool.and_eq_true, decide_eq_true_eq, old]
  constructor
  · rintro (previous | ⟨j, hj, equal⟩)
    · exact Or.inr previous
    · left
      subst address
      rw [Lower.add_toNat addr j (by omega)]
      omega
  · rintro (⟨lower, upper⟩ | previous)
    · right
      refine ⟨address.toNat-addr.toNat, by omega, ?_⟩
      apply BitVec.eq_of_toNat_eq
      rw [Lower.add_toNat addr _ (by omega)]
      omega
    · exact Or.inl previous

theorem source_store_private_ne {p : Program} {a : EntryInput} {state : State}
    (mem : Mem) (contract : InputContract p a mem) (frameWrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    {event : Showcase.FragmentV1.Access} (allowed : Showcase.FragmentV1.AccessAllowed p a state event)
    (nonprivate : event.role ≠ .frames) (offset : Nat) (bound : offset+8 ≤ p.entry.frameBytes)
    (i : Nat) (hi : i < 8) (j : Nat) (hj : j < event.bytes) :
    a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i ≠ event.addr+BitVec.ofNat 64 j := by
  obtain ⟨region, hm, _, role, nowrap, lower, upper, _⟩ := allowed
  have regionRole : region.role ≠ .frames := by rw [role]; exact nonprivate
  have inside : region.Contains (event.addr+BitVec.ofNat 64 j) := by
    rw [Showcase.FragmentV1.Region.Contains, Lower.add_toNat event.addr j (by
      dsimp only [Showcase.FragmentV1.Region.NoWrap] at nowrap; omega)]
    omega
  exact Ne.symm (public_private_ne p a mem contract frameWrap offset bound region hm regionRole _ inside i hi)

theorem fieldStore_segment {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : DataRel p image a ir s) (ty : Ty) (scalar : ty ≠ .lane128) (addr : Addr)
    (region : Name) (role : BufferRole) (site : Site) (value : Value)
    (typed : ty.accepts value = true)
    (allowed : Showcase.FragmentV1.AccessAllowed p a ir.state ⟨region, role, true, addr, ty.bytes, site⟩)
    (nonprivate : role ≠ .frames) (address : s.machine.x 1 = addr) (valueAt : s.machine.x 0 = valueBits value)
    (start : Nat) (slice : CodeSlice image (fieldStore ty) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧
      DataRel p image a {ir with state := ({ir.state with mem := value.write ir.state.mem addr}).markInitialized addr ty.bytes} t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (start+4*(fieldStore ty).length) := by
  obtain ⟨oldPC, related⟩ := data
  have data : DataRel p image a ir s := ⟨oldPC, related⟩
  have bytes := (scalar_size_bytes ty scalar).1
  have linear : Validator.Lower.FragmentV1.Recipe.linear (fieldStore ty) = true := compactMemoryAt_linear _ _ _ _ _
  have located := CodeSlice.located (s := s) slice linear related.snapshot.1 pc
  have access := source_access_machine data allowed nonprivate
  have code : fieldStore ty = [.memory false (scalarSize ty) (reg 0) (reg 1) (.offset 0)] := by
    simp only [fieldStore, compactMemoryAt, directOffset_zero, ite_true]
    rfl
  have safe : Word.Safe (fieldStore ty) s := by
    rw [code]
    refine ⟨?_, trivial⟩
    intro event hm
    have same : event = ⟨false, addr, ty.bytes⟩ := by
      have zero (x : Addr) : x+(0 : Addr) = x := BitVec.add_zero x
      simpa only [Lower.accesses, Arm64.address, read_reg, address, zero, bytes, List.mem_singleton] using hm
    exact same ▸ access
  let t := Word.execute (fieldStore ty) s
  have memory : t.machine.mem = value.write s.machine.mem addr := by
    rw [Word.execute_machine, fieldStore, compactMemoryAt_store _ _ _ _ _ (scalarSize_ne_q _ scalar) (by decide) (by decide)]
    have zero (x : Addr) : x+BitVec.ofNat 64 0 = x := BitVec.add_zero x
    rw [address, zero, valueAt]
    exact scalar_store_value ty value s.machine.mem addr scalar typed
  have privateSlot (offset : Nat) (bound : offset+8 ≤ p.entry.frameBytes) :
      SlotSame s t (a.frames+BitVec.ofNat 64 offset) := by
    have sameByte (i : Nat) (hi : i < 8) := Simulation.Statements.Data.compactStore_outside_scalar s (scalarSize ty) 0 1 0
      (scalarSize_ne_q ty scalar) (by decide) (by decide) (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i)
      (fun j hj => by
        have separate := source_store_private_ne s.entry.machine.mem related.entryContract related.artifactEntry.frameNoWrap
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
  have preserved := Word.reserved_execute (fieldStore ty) s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  refine ⟨t, ⟨_, rfl, located, safe⟩, ?_, ?_⟩
  · apply dataRel_public_effect static (s := withPC s oldPC) (t := t) related
      (value.write ir.state.mem addr) ((ir.state.markInitialized addr ty.bytes).initialized) same
      (Word.execute_entry _ _) (placed_safe_code data _ safe)
    · intro r hr role address inside
      rw [memory]
      exact value_write_congr_at value s.machine.mem ir.state.mem addr address (related.publicMemory r hr role address inside)
    · intro r hr role publicAddr inside
      exact store_initialized_at s ir.state ty addr publicAddr address access.1 scalar (related.publicInitialized r hr role publicAddr inside)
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

#print axioms fieldStore_segment
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
