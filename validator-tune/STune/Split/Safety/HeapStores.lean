import STune.Split.Safety.Heap
import STune.Split.Safety.ValueSteps

/-! [inferred] Equal ordinary stores preserve all demanded bytes. A private
store with a dead payload is framed away from public bytes, the literal tail,
and every different demanded aligned word. Ghost writes depend only on the
address and width, including for saved-link stores.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve actual byte and initialization relations through stores.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem writeLE_same_at (source target : Mem) (base : Addr) (bytes : Nat) (value : BitVec (8*bytes)) (address : Addr)
    (related : (∀ byte, byte < bytes → address ≠ base+BitVec.ofNat 64 byte) → source address = target address) :
    (source.writeLE base bytes value) address = (target.writeLE base bytes value) address := by
  induction bytes generalizing source target base with
  | zero => exact related (by intro byte bound; omega)
  | succ bytes ih =>
    apply ih
    intro tailOutside
    by_cases hit : address = base
    · simp only [hit,↓reduceIte]
    · simp only [hit,↓reduceIte]
      apply related
      intro byte bound
      cases byte with
      | zero => simpa using hit
      | succ byte =>
        have outside := tailOutside byte (by omega)
        have sum : (base+1)+BitVec.ofNat 64 byte = base+BitVec.ofNat 64 (byte+1) := by
          rw [BitVec.ofNat_add]
          bv_omega
        simpa only [sum,Nat.succ_eq_add_one] using outside

theorem pool_outside_frame (run : Run) (address : Addr) (pool : PoolByte run.a address) :
    ¬(run.a.frames.toNat ≤ address.toNat ∧ address.toNat < run.a.frames.toNat+25904) := by
  obtain ⟨byte,bound,rfl⟩ := pool
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,DecodeFacts.word_count]
  have inside : (SPromote.ShiftedRegions.image run.a).Contains (run.a.imageBase+BitVec.ofNat 64 (24108+byte)) := by
    apply Hoare.CoreRules.region_offset_contains (SPromote.ShiftedRegions.image run.a) run.entry.noWrap
    change 24108+byte < run.a.imageBytes
    omega
  have separate := privateFrameRegion_disjoint run.contract (SPromote.ShiftedRegions.image_mem lexerS3 run.a) (by simp [SPromote.ShiftedRegions.image])
  change run.a.frames.toNat+25904 ≤ run.a.imageBase.toNat ∨ run.a.imageBase.toNat+run.a.imageBytes ≤ run.a.frames.toNat at separate
  change run.a.imageBase.toNat ≤ _ ∧ _ < run.a.imageBase.toNat+run.a.imageBytes at inside
  omega

theorem frame_bytes_distinct (frame : Addr) (nowrap : frame.toNat+25904 ≤ 2^64)
    (left right i j : Nat) (leftAligned : left%8 = 0) (rightAligned : right%8 = 0)
    (leftBound : left+8 ≤ 25904) (rightBound : right+8 ≤ 25904)
    (different : left ≠ right) (hi : i < 8) (hj : j < 8) :
    frame+BitVec.ofNat 64 (left+i) ≠ frame+BitVec.ofNat 64 (right+j) := by
  intro equal
  have numeric := congrArg BitVec.toNat equal
  rw [Lower.add_toNat frame (left+i) (by omega),Lower.add_toNat frame (right+j) (by omega)] at numeric
  omega

theorem heap_common_store (run : Run) (before after : List Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run before source target) (subset : ∀ offset ∈ after, offset ∈ before)
    (size : Size) (input base otherInput otherBase : Reg) (mode otherMode : Address)
    (scalar : size ≠ .q) (noWriteback : (Arm64.address source.machine base mode).2 = none)
    (otherNoWriteback : (Arm64.address target.machine otherBase otherMode).2 = none)
    (address : (Arm64.address source.machine base mode).1 = (Arm64.address target.machine otherBase otherMode).1)
    (payload : source.machine.readX input = target.machine.readX otherInput) :
    Heap run after (Word.exec (.memory false size input base mode) source)
      (Word.exec (.memory false size otherInput otherBase otherMode) target) := by
  have previous := heap_restrict run before after source target heap subset
  refine ⟨heap.regions,heap.targetRegions,?_,?_,?_,?_⟩
  · change (Arm64.exec (.memory false size input base mode) source.machine).x 6 = _
    rw [memory_store source.machine size input base mode scalar noWriteback]
    exact heap.sourceBase
  · change (Arm64.exec (.memory false size otherInput otherBase otherMode) target.machine).x 6 = _
    rw [memory_store target.machine size otherInput otherBase otherMode scalar otherNoWriteback]
    exact heap.targetBase
  · intro byte member
    change (Arm64.exec (.memory false size input base mode) source.machine).mem byte =
      (Arm64.exec (.memory false size otherInput otherBase otherMode) target.machine).mem byte
    rw [memory_store source.machine size input base mode scalar noWriteback,
      memory_store target.machine size otherInput otherBase otherMode scalar otherNoWriteback]
    simp only [address,payload]
    exact SPromote.PrivateMemory.common_store (DataByte run.a after) source.machine.mem target.machine.mem previous.bytes
      _ _ _ byte member
  · apply ghosts_exec source target _ _ heap.ghosts
    change [((Arm64.address source.machine base mode).1,size.bytes)] = [((Arm64.address target.machine otherBase otherMode).1,size.bytes)]
    rw [address]

theorem heap_private_store (run : Run) (before after : List Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run before source target) (bounded : MemoryBounds after)
    (input base otherInput otherBase : Reg) (mode otherMode : Address) (offset : Addr) (aligned : offset.toNat%8 = 0) (within : offset.toNat+8 ≤ 25904)
    (noWriteback : (Arm64.address source.machine base mode).2 = none)
    (otherNoWriteback : (Arm64.address target.machine otherBase otherMode).2 = none)
    (givenSourceAddress : (Arm64.address source.machine base mode).1 = run.a.frames+offset)
    (givenTargetAddress : (Arm64.address target.machine otherBase otherMode).1 = run.a.frames+offset)
    (carry : ∀ cell ∈ after, cell ≠ offset.toNat → cell ∈ before)
    (payload : source.machine.readX input = target.machine.readX otherInput ∨ offset.toNat ∉ after) :
    Heap run after (Word.exec (.memory false .x input base mode) source)
      (Word.exec (.memory false .x otherInput otherBase otherMode) target) := by
  have frameNoWrap : run.a.frames.toNat+25904 ≤ 2^64 := run.entry.frameNoWrap
  let address := run.a.frames+offset
  have sourceAddress : (Arm64.address source.machine base mode).1 = address := givenSourceAddress
  have targetAddress : (Arm64.address target.machine otherBase otherMode).1 = address := givenTargetAddress
  have previous : ∀ byte, DataByte run.a after byte →
      (∀ written, written < 8 → byte ≠ address+BitVec.ofNat 64 written) → source.machine.mem byte = target.machine.mem byte := by
    intro byte member outside
    apply heap.bytes byte
    rcases member with visible | pool | ⟨cell,member,i,bound,equal⟩
    · exact Or.inl visible
    · exact Or.inr (Or.inl pool)
    · by_cases hit : cell = offset.toNat
      · subst cell
        apply False.elim
        apply outside i bound
        rw [equal]
        dsimp only [address]
        rw [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
      · exact Or.inr (Or.inr ⟨cell,carry cell member hit,i,bound,equal⟩)
  refine ⟨heap.regions,heap.targetRegions,?_,?_,?_,?_⟩
  · change (Arm64.exec (.memory false .x input base mode) source.machine).x 6 = _
    rw [memory_store source.machine .x input base mode (by decide) noWriteback]
    exact heap.sourceBase
  · change (Arm64.exec (.memory false .x otherInput otherBase otherMode) target.machine).x 6 = _
    rw [memory_store target.machine .x otherInput otherBase otherMode (by decide) otherNoWriteback]
    exact heap.targetBase
  · intro byte member
    change (Arm64.exec (.memory false .x input base mode) source.machine).mem byte =
      (Arm64.exec (.memory false .x otherInput otherBase otherMode) target.machine).mem byte
    rw [memory_store source.machine .x input base mode (by decide) noWriteback,
      memory_store target.machine .x otherInput otherBase otherMode (by decide) otherNoWriteback]
    dsimp only
    change source.machine.mem.writeLE _ 8 _ byte = target.machine.mem.writeLE _ 8 _ byte
    rw [sourceAddress,targetAddress]
    rcases payload with equal | dead
    · rw [equal]
      exact writeLE_same_at source.machine.mem target.machine.mem address 8 _ byte (previous byte member)
    · have outside : ∀ written, written < 8 → byte ≠ address+BitVec.ofNat 64 written := by
        intro written writtenBound equal
        have combined : run.a.frames+offset+BitVec.ofNat 64 written =
            run.a.frames+BitVec.ofNat 64 (offset.toNat+written) := by
          rw [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
        rcases member with visible | pool | ⟨cell,member,i,bound,coordinate⟩
        · apply SClean.PrivateFrame.outside run.a run.memory run.contract byte visible
          rw [equal]
          dsimp only [address]
          rw [combined,
            Lower.add_toNat run.a.frames (offset.toNat+written) (by omega)]
          omega
        · apply pool_outside_frame run byte pool
          rw [equal]
          dsimp only [address]
          rw [combined,
            Lower.add_toNat run.a.frames (offset.toNat+written) (by omega)]
          omega
        · have different : cell ≠ offset.toNat := by intro same; exact dead (same ▸ member)
          apply frame_bytes_distinct run.a.frames run.entry.frameNoWrap cell offset.toNat i written
            (bounded cell member).1 aligned (bounded cell member).2.1 within different bound writtenBound
          rw [←coordinate,equal]
          dsimp only [address]
          rw [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
      rw [Showcase.writeLE_frame source.machine.mem address byte 8 _ outside,
        Showcase.writeLE_frame target.machine.mem address byte 8 _ outside]
      exact previous byte member outside
  · apply ghosts_exec source target _ _ heap.ghosts
    change [((Arm64.address source.machine base mode).1,8)] = [((Arm64.address target.machine otherBase otherMode).1,8)]
    rw [sourceAddress,targetAddress]

end STune.Split.Safety
