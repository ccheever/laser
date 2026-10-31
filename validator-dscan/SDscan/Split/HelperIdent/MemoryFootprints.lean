import SDscan.Split.HelperIdent.MemorySemantics

/-! [inferred] Read values and defined-byte ghosts transfer on ordinary,
pool and explicitly live private homes. Actual frame/read monitors justify
indirect accesses independently of a safe execution's mere existence.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain every contextual memory footprint.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure ReadPair (source target : FragmentV1Machine.State) (address : Addr) (bytes : Nat) : Prop where
  value : source.machine.mem.readLE address bytes = target.machine.mem.readLE address bytes
  ghosts : ∀ byte, byte < bytes → source.initialized (address+BitVec.ofNat 64 byte) = target.initialized (address+BitVec.ofNat 64 byte)

theorem common_read (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : Pair run index source target) (address : Addr) (bytes : Nat)
    (footprint : ∀ byte, byte < bytes → Common run.a (address+BitVec.ofNat 64 byte)) :
    ReadPair source target address bytes := by
  refine ⟨?_,fun byte bound => (pair.memory _ (footprint byte bound)).2⟩
  apply Lower.readLE_congr
  intro byte bound
  exact (pair.memory _ (footprint byte bound)).1

theorem frame_common (run : Run 0) (offset : Nat) (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904)
    (outside : offset ∉ ignoredSlots) (byte : Nat) (bound : byte < 8) :
    Common run.a (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  refine ⟨Or.inl ?_,cell_outside run.a run.entry.frameNoWrap offset aligned bounded outside byte bound⟩
  refine ⟨privateFrameRegion lexerS3 run.a,by simp [SPromote.ShiftedRegions.fixedRegions],?_⟩
  have number := SPromote.PrivateMemory.byte_toNat run.a.frames (offset+byte) 25904 run.entry.frameNoWrap (by omega)
  change run.a.frames.toNat ≤ _ ∧ _ < run.a.frames.toNat+25904
  rw [BitVec.add_assoc,←BitVec.ofNat_add,number]
  omega

theorem frame_read (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : Pair run index source target) (offset : Nat) (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904)
    (liveOrOutside : offset ∈ (row index).homes ∨ offset ∉ ignoredSlots) :
    ReadPair source target (run.a.frames+BitVec.ofNat 64 offset) 8 := by
  rcases liveOrOutside with live | outside
  · have cell := pair.homes offset live
    exact ⟨cell.1,cell.2⟩
  · exact common_read run index source target pair _ 8 (frame_common run offset aligned bounded outside)

theorem regions (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State) (pair : Pair run index source target) :
    source.entry.regions = target.entry.regions := by
  rw [pair.sourceEntry,pair.targetEntry,run.entry.canonical]
  rfl

theorem access_transfer (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (event : Lower.Access) (safe : AccessAllowed source event)
    (ghosts : event.load = true → ∀ byte, byte < event.bytes → source.initialized (event.addr+BitVec.ofNat 64 byte) = target.initialized (event.addr+BitVec.ofNat 64 byte)) :
    AccessAllowed target event := by
  obtain ⟨nowrap,region,member,regionWrap,lower,upper,defined⟩ := safe
  refine ⟨nowrap,region,by rw [←regions run index source target pair]; exact member,regionWrap,lower,upper,?_⟩
  cases load : event.load with
  | false => simpa only [load,Bool.false_eq_true,↓reduceIte] using defined
  | true =>
    simp only [load,↓reduceIte] at defined ⊢
    intro byte bound
    rw [←ghosts load byte bound]
    exact defined byte bound

theorem memory_accesses (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (s : Arm64.State) :
    Lower.accesses (.memory load size rt rn mode) s = [⟨load,(Arm64.address s rn mode).1,size.bytes⟩] := rfl

theorem ignored_ranges : ∀ offset ∈ ignoredSlots,
    (2224 ≤ offset ∧ offset < 2816) ∨ (8384 ≤ offset ∧ offset < 8976) := by decide +kernel

#print axioms frame_read
#print axioms access_transfer
end SDscan.Split.HelperIdent.Contextual
